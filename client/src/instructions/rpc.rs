use anyhow::{anyhow, Result};
use solana_client::{
    rpc_client::RpcClient,
    rpc_config::{RpcSendTransactionConfig, RpcSimulateTransactionConfig},
    rpc_request::RpcRequest,
    rpc_response::{RpcResult, RpcSimulateTransactionResult},
};
use solana_commitment_config::CommitmentConfig;
use solana_compute_budget_interface::ComputeBudgetInstruction;
use solana_sdk::{
    account::Account, instruction::Instruction, program_pack::Pack as TokenPack, pubkey::Pubkey,
    signature::Signature, transaction::Transaction,
};
use std::convert::Into;

pub fn simulate_transaction(
    client: &RpcClient,
    transaction: &Transaction,
    sig_verify: bool,
    cfg: CommitmentConfig,
) -> RpcResult<RpcSimulateTransactionResult> {
    let serialized_encoded = bs58::encode(bincode::serialize(transaction).unwrap()).into_string();
    client.send(
        RpcRequest::SimulateTransaction,
        serde_json::json!([serialized_encoded, {
            "sigVerify": sig_verify, "commitment": cfg.commitment
        }]),
    )
}

/// Probe the complete instruction list without signing or submitting it.
pub fn with_estimated_compute_limit(
    client: &RpcClient,
    payer: &Pubkey,
    mut instructions: Vec<Instruction>,
) -> Result<Vec<Instruction>> {
    const MAX_UNITS: u32 = 1_400_000;
    instructions.insert(
        0,
        ComputeBudgetInstruction::set_compute_unit_limit(MAX_UNITS),
    );
    let probe = Transaction::new_with_payer(&instructions, Some(payer));
    let result = client
        .simulate_transaction_with_config(
            &probe,
            RpcSimulateTransactionConfig {
                replace_recent_blockhash: true,
                commitment: Some(CommitmentConfig::confirmed()),
                ..Default::default()
            },
        )?
        .value;
    if let Some(err) = result.err {
        return Err(anyhow!("compute estimation failed: {err}"));
    }
    let used = result
        .units_consumed
        .filter(|units| (1..=u64::from(MAX_UNITS)).contains(units))
        .ok_or_else(|| anyhow!("simulation returned no valid compute unit count"))?;
    let limit = (used * 110).div_ceil(100).min(u64::from(MAX_UNITS));
    instructions[0] = ComputeBudgetInstruction::set_compute_unit_limit(limit as u32);
    Ok(instructions)
}

pub fn send_txn(client: &RpcClient, txn: &Transaction, wait_confirm: bool) -> Result<Signature> {
    Ok(client.send_and_confirm_transaction_with_spinner_and_config(
        txn,
        if wait_confirm {
            CommitmentConfig::confirmed()
        } else {
            CommitmentConfig::processed()
        },
        RpcSendTransactionConfig {
            skip_preflight: true,
            ..RpcSendTransactionConfig::default()
        },
    )?)
}

pub fn get_token_account<T: TokenPack>(client: &RpcClient, addr: &Pubkey) -> Result<T> {
    let account = client
        .get_account_with_commitment(addr, CommitmentConfig::processed())?
        .value
        .map_or(Err(anyhow!("Account not found")), Ok)?;
    T::unpack_from_slice(&account.data).map_err(Into::into)
}

pub fn get_multiple_accounts(
    client: &RpcClient,
    pubkeys: &[Pubkey],
) -> Result<Vec<Option<Account>>> {
    Ok(client.get_multiple_accounts(pubkeys)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CommandsName, Opts};
    use clap::Parser;
    use serde_json::json;
    use std::collections::HashMap;

    fn client(units: Option<u64>, err: serde_json::Value) -> RpcClient {
        RpcClient::new_mock_with_mocks(
            "succeeds",
            HashMap::from([(
                RpcRequest::SimulateTransaction,
                json!({
                    "context": { "slot": 1 },
                    "value": { "err": err, "logs": [], "unitsConsumed": units }
                }),
            )]),
        )
    }

    fn instructions() -> Vec<Instruction> {
        vec![
            Instruction::new_with_bytes(Pubkey::new_unique(), &[1], vec![]),
            Instruction::new_with_bytes(Pubkey::new_unique(), &[2], vec![]),
        ]
    }

    #[test]
    fn estimates_with_margin_and_preserves_instructions() {
        let payer = Pubkey::new_unique();
        let original = instructions();
        let result = with_estimated_compute_limit(
            &client(Some(123_457), json!(null)),
            &payer,
            original.clone(),
        )
        .unwrap();

        assert_eq!(
            result[0],
            ComputeBudgetInstruction::set_compute_unit_limit(135_803)
        );
        assert_eq!(&result[1..], original.as_slice());
    }

    #[test]
    fn caps_estimate_at_runtime_limit() {
        let result = with_estimated_compute_limit(
            &client(Some(1_400_000), json!(null)),
            &Pubkey::new_unique(),
            instructions(),
        )
        .unwrap();

        assert_eq!(
            result[0],
            ComputeBudgetInstruction::set_compute_unit_limit(1_400_000)
        );
    }

    #[test]
    fn rejects_failed_zero_and_missing_simulations() {
        for (units, err) in [
            (Some(1), json!("BlockhashNotFound")),
            (Some(1_400_001), json!(null)),
            (Some(0), json!(null)),
            (None, json!(null)),
        ] {
            assert!(with_estimated_compute_limit(
                &client(units, err),
                &Pubkey::new_unique(),
                instructions(),
            )
            .is_err());
        }
    }

    #[test]
    fn parses_estimate_opt_in_without_dropping_simulate() {
        let increase = Opts::try_parse_from([
            "client",
            "increase-liquidity",
            "1",
            "2",
            "--is-base-0",
            "100",
        ])
        .unwrap();
        assert!(matches!(
            increase.command,
            CommandsName::IncreaseLiquidity {
                estimate_compute: false,
                ..
            }
        ));

        let decrease = Opts::try_parse_from([
            "client",
            "decrease-liquidity",
            "1",
            "2",
            "--simulate",
            "--estimate-compute",
        ])
        .unwrap();
        assert!(matches!(
            decrease.command,
            CommandsName::DecreaseLiquidity {
                estimate_compute: true,
                simulate: true,
                ..
            }
        ));
    }
}
