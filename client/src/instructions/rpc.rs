use anyhow::{anyhow, Context, Result};
use solana_client::{
    rpc_client::{RpcClient, SerializableTransaction},
    rpc_config::RpcSendTransactionConfig,
    rpc_request::RpcRequest,
    rpc_response::{RpcResult, RpcSimulateTransactionResult},
};
use solana_commitment_config::CommitmentConfig;
use solana_sdk::{
    account::Account, program_pack::Pack as TokenPack, pubkey::Pubkey, signature::Signature,
    transaction::Transaction,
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

pub fn send_txn(
    client: &RpcClient,
    txn: &Transaction,
    rpc_retries: Option<usize>,
) -> Result<Signature> {
    let signature = *txn
        .signatures
        .first()
        .filter(|sig| **sig != Signature::default())
        .context("missing transaction signature")?;
    let commitment = CommitmentConfig::confirmed();
    // A durable nonce is not a recent blockhash. Let the SDK choose its confirmation deadline.
    if txn.uses_durable_nonce() {
        return client
            .send_and_confirm_transaction_with_spinner_and_config(
                txn,
                commitment,
                RpcSendTransactionConfig {
                    skip_preflight: true,
                    max_retries: rpc_retries,
                    ..Default::default()
                },
            )
            .with_context(|| format!("check transaction {signature} before retrying"));
    }

    let blockhash = &txn.message.recent_blockhash;
    let result = client
        .send_transaction_with_config(
            txn,
            RpcSendTransactionConfig {
                skip_preflight: true,
                max_retries: rpc_retries,
                ..Default::default()
            },
        )
        .and_then(|_| client.confirm_transaction_with_spinner(&signature, blockhash, commitment));

    let error = match result {
        Ok(()) => return Ok(signature),
        Err(err) if err.get_transaction_error().is_some() => {
            return Err(err).with_context(|| format!("transaction {signature} failed"));
        }
        Err(err) => err,
    };
    // A lost response can hide a successful send. Expiry alone cannot rule out execution.
    let validity = match client.is_blockhash_valid(blockhash, CommitmentConfig::processed()) {
        Ok(true) => "RPC reports the blockhash is still valid",
        Ok(false) => "RPC reports the blockhash is no longer valid",
        Err(_) => "blockhash validity is unknown",
    };
    Err(error).with_context(|| format!("could not confirm transaction {signature} ({validity}). Check its status before retrying"))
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
mod submission_tests {
    use super::*;
    use crate::Opts;
    use clap::Parser;
    use serde_json::json;
    use solana_sdk::{
        hash::Hash,
        signature::{Keypair, Signer},
    };
    use std::collections::HashMap;

    fn signed_transaction() -> Transaction {
        let payer = Keypair::new();
        Transaction::new_signed_with_payer(
            &[],
            Some(&payer.pubkey()),
            &[&payer],
            Hash::new_unique(),
        )
    }

    #[test]
    fn returns_the_confirmed_signature() {
        let tx = signed_transaction();
        let client = RpcClient::new_mock("succeeds");
        assert_eq!(send_txn(&client, &tx, None).unwrap(), tx.signatures[0]);
    }

    #[test]
    fn reports_the_original_signature_even_if_the_send_response_is_lost() {
        let tx = signed_transaction();
        for (valid, expected) in [
            (json!(true), "still valid"),
            (json!(false), "no longer valid"),
            (json!(null), "unknown"),
        ] {
            let mocks = HashMap::from([
                (RpcRequest::SendTransaction, json!(null)),
                (
                    RpcRequest::IsBlockhashValid,
                    json!({"context": {"slot": 1}, "value": valid}),
                ),
            ]);
            let client = RpcClient::new_mock_with_mocks("succeeds", mocks);
            let error = send_txn(&client, &tx, Some(0)).unwrap_err();
            assert!(error.to_string().contains(&tx.signatures[0].to_string()));
            assert!(error.to_string().contains(expected), "{error:#}");
            assert!(error.source().is_some());
        }
    }

    #[test]
    fn rejects_a_remote_signature_mismatch() {
        let tx = signed_transaction();
        let error = send_txn(&RpcClient::new_mock("malicious"), &tx, None).unwrap_err();
        assert!(error.to_string().contains(&tx.signatures[0].to_string()));
        assert!(format!("{error:#}").contains("mismatched signature"));
    }

    #[test]
    fn distinguishes_execution_failure_from_unknown_status() {
        let tx = signed_transaction();
        let error = send_txn(&RpcClient::new_mock("account_in_use"), &tx, Some(3)).unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("transaction {} failed", tx.signatures[0])
        );
        assert!(format!("{error:#}").to_lowercase().contains("in use"));
    }

    #[test]
    fn rejects_a_missing_signature() {
        let client = RpcClient::new_mock("succeeds");
        let mut tx = signed_transaction();
        tx.signatures[0] = Signature::default();
        assert!(send_txn(&client, &tx, None).is_err());
        tx.signatures.clear();
        assert!(send_txn(&client, &tx, None).is_err());
    }

    #[test]
    fn accepts_an_optional_rpc_retry_limit() {
        let default = Opts::try_parse_from(["client", "wrap-sol", "1"]).unwrap();
        assert_eq!(default.max_retries, None);
        let zero = Opts::try_parse_from(["client", "--max-retries", "0", "wrap-sol", "1"]).unwrap();
        assert_eq!(zero.max_retries, Some(0));
        let limit =
            Opts::try_parse_from(["client", "wrap-sol", "1", "--max-retries", "3"]).unwrap();
        assert_eq!(limit.max_retries, Some(3));
        assert!(Opts::try_parse_from(["client", "--max-retries", "-1", "wrap-sol", "1"]).is_err());
    }
}
