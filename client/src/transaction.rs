use anyhow::{ensure, Context, Result};
use clap::Args;
use solana_commitment_config::CommitmentConfig;
use solana_compute_budget_interface::ComputeBudgetInstruction;
use solana_message::{
    v1::{self, TransactionConfig},
    Hash, Instruction, Message, VersionedMessage,
};
use solana_rpc_client::rpc_client::RpcClient;
use solana_rpc_client_api::config::{RpcSendTransactionConfig, RpcSimulateTransactionConfig};
use solana_sdk::signature::{Keypair, Signer};
use solana_transaction::versioned::VersionedTransaction;
use std::num::NonZeroU32;

const COMPUTE_UNIT_LIMIT: u32 = 1_400_000;

#[derive(Debug, Args, Default)]
pub struct TransactionOptions {
    /// Simulate the signed transaction without submitting it.
    #[arg(short, long)]
    simulate: bool,

    /// Use a V1 transaction with this loaded account data limit in bytes.
    #[arg(long)]
    v1_loaded_accounts_bytes: Option<NonZeroU32>,

    /// Total V1 priority fee in lamports.
    #[arg(long, requires = "v1_loaded_accounts_bytes")]
    v1_priority_fee_lamports: Option<u64>,
}

impl TransactionOptions {
    fn build(
        &self,
        mut instructions: Vec<Instruction>,
        signers: &[&Keypair],
        blockhash: Hash,
    ) -> Result<VersionedTransaction> {
        let payer = signers.first().context("missing fee payer")?.pubkey();
        let message = if let Some(bytes) = self.v1_loaded_accounts_bytes {
            ensure!(
                !instructions
                    .iter()
                    .any(|ix| solana_compute_budget_interface::check_id(&ix.program_id)),
                "V1 compute limits and fees must be set in the message config"
            );
            let mut config = TransactionConfig::empty().with_compute_unit_limit(COMPUTE_UNIT_LIMIT);
            config.loaded_accounts_data_size_limit = Some(bytes.get());
            config.priority_fee = self.v1_priority_fee_lamports;
            let message =
                v1::Message::try_compile_with_config(&payer, &instructions, blockhash, config)?;
            message.validate()?;
            // Message::size excludes the version byte and trailing signatures.
            let signatures =
                usize::from(message.header.num_required_signatures) * v1::SIGNATURE_SIZE;
            ensure!(
                1 + message.size() + signatures <= v1::MAX_TRANSACTION_SIZE,
                "V1 transaction exceeds the maximum wire size"
            );
            VersionedMessage::V1(message)
        } else {
            instructions.insert(
                0,
                ComputeBudgetInstruction::set_compute_unit_limit(COMPUTE_UNIT_LIMIT),
            );
            VersionedMessage::Legacy(Message::new_with_blockhash(
                &instructions,
                Some(&payer),
                &blockhash,
            ))
        };
        Ok(VersionedTransaction::try_new(message, signers)?)
    }

    pub fn execute(
        &self,
        url: &str,
        instructions: Vec<Instruction>,
        signers: &[&Keypair],
    ) -> Result<()> {
        self.execute_with_client(&RpcClient::new(url), instructions, signers)
    }

    fn execute_with_client(
        &self,
        client: &RpcClient,
        instructions: Vec<Instruction>,
        signers: &[&Keypair],
    ) -> Result<()> {
        let tx = self.build(instructions, signers, client.get_latest_blockhash()?)?;
        if self.simulate {
            let result = client.simulate_transaction_with_config(
                &tx,
                RpcSimulateTransactionConfig {
                    sig_verify: true,
                    commitment: Some(CommitmentConfig::confirmed()),
                    ..Default::default()
                },
            )?;
            println!("{:#?}", result);
        } else {
            let signature = client.send_and_confirm_transaction_with_spinner_and_config(
                &tx,
                CommitmentConfig::confirmed(),
                RpcSendTransactionConfig {
                    skip_preflight: true,
                    ..Default::default()
                },
            )?;
            println!("{}", signature);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CommandsName, Opts};
    use clap::Parser;
    use solana_message::AccountMeta;
    use solana_sdk::{pubkey::Pubkey, transaction::Transaction};

    fn instruction(signer: Pubkey) -> Instruction {
        Instruction::new_with_bytes(
            Pubkey::new_unique(),
            &[1, 2, 3],
            vec![AccountMeta::new(signer, true)],
        )
    }

    fn v1() -> TransactionOptions {
        TransactionOptions {
            v1_loaded_accounts_bytes: NonZeroU32::new(4_000_000),
            v1_priority_fee_lamports: Some(123),
            ..Default::default()
        }
    }

    #[test]
    fn default_matches_the_original_signed_transaction() {
        let payer = Keypair::new();
        let ix = instruction(payer.pubkey());
        let hash = Hash::new_unique();
        let tx = TransactionOptions::default()
            .build(vec![ix.clone()], &[&payer], hash)
            .unwrap();
        let legacy = Transaction::new_signed_with_payer(
            &[
                ComputeBudgetInstruction::set_compute_unit_limit(1_400_000),
                ix,
            ],
            Some(&payer.pubkey()),
            &[&payer],
            hash,
        );
        assert_eq!(legacy.message_data(), tx.message.serialize());
        assert_eq!(legacy.signatures, tx.signatures);
    }

    #[test]
    fn v1_preserves_the_mint_signer_and_moves_budget_to_config() {
        let payer = Keypair::new();
        let mint = Keypair::new();
        let ix = instruction(mint.pubkey());
        let hash = Hash::new_unique();
        let tx = v1()
            .build(vec![ix.clone()], &[&payer, &mint], hash)
            .unwrap();
        let data = tx.message.serialize();
        assert_eq!(
            tx.signatures,
            [payer.sign_message(&data), mint.sign_message(&data)]
        );
        let VersionedMessage::V1(message) = tx.message else {
            panic!("expected V1")
        };
        assert_eq!(message.config.compute_unit_limit, Some(1_400_000));
        assert_eq!(
            message.config.loaded_accounts_data_size_limit,
            Some(4_000_000)
        );
        assert_eq!(message.config.priority_fee, Some(123));
        assert_eq!(message.instructions.len(), 1);
        assert_eq!(message.instructions[0].data, ix.data);
        assert!(v1().build(vec![ix], &[&payer], hash).is_err());
    }

    #[test]
    fn v1_rejects_budget_instructions_and_oversize_transactions() {
        let payer = Keypair::new();
        let hash = Hash::new_unique();
        let budget = ComputeBudgetInstruction::set_compute_unit_price(5);
        assert!(v1().build(vec![budget], &[&payer], hash).is_err());
        let mut ix = instruction(payer.pubkey());
        let tx = v1().build(vec![ix.clone()], &[&payer], hash).unwrap();
        let remaining =
            v1::MAX_TRANSACTION_SIZE - tx.message.serialize().len() - v1::SIGNATURE_SIZE;
        ix.data.extend(vec![0; remaining]);
        v1().build(vec![ix.clone()], &[&payer], hash).unwrap();
        ix.data.push(0);
        assert!(v1().build(vec![ix], &[&payer], hash).is_err());
    }

    #[test]
    fn swap_flags_require_a_positive_loaded_accounts_limit_for_v1_fees() {
        let key = Pubkey::new_unique().to_string();
        let args = [
            "client",
            "swap-v2",
            &key,
            &key,
            "1",
            "--simulate",
            "--v1-priority-fee-lamports",
            "25",
        ];
        assert!(Opts::try_parse_from(args).is_err());
        let parse = |value| {
            Opts::try_parse_from(
                args.into_iter()
                    .chain(["--v1-loaded-accounts-bytes", value]),
            )
        };
        assert!(parse("0").is_err());
        let CommandsName::SwapV2 { transaction, .. } = parse("4000000").unwrap().command else {
            panic!("expected swap-v2")
        };
        assert!(transaction.simulate);
        assert_eq!(transaction.v1_priority_fee_lamports, Some(25));
    }

    #[test]
    fn rpc_client_simulates_and_submits_v1() {
        let payer = Keypair::new();
        let rpc = RpcClient::new_mock("succeeds".to_string());
        for simulate in [true, false] {
            TransactionOptions { simulate, ..v1() }
                .execute_with_client(&rpc, vec![instruction(payer.pubkey())], &[&payer])
                .unwrap();
        }
    }
}
