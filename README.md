Raydium-Amm-v3 is an open-sourced concentrated liquidity market maker (CLMM) program built for the Solana ecosystem.

**Concentrated Liquidity Market Maker (CLMM)** pools allow liquidity providers to select a specific price range at which liquidity is active for trades within a pool. This is in contrast to constant product Automated Market Maker (AMM) pools, where all liquidity is spread out on a price curve from 0 to ∞. For LPs, CLMM design enables capital to be deployed with higher efficiency and earn increased yield from trading fees. For traders, CLMMs improve liquidity depth around the current price which translates to better prices and lower price impact on swaps. CLMM pools can be configured for pairs with different volatility.

## Environment Setup

1. Install `Rust`

   ```shell
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup default 1.86.0
   ```

2. Install `Solana`

   ```shell
   sh -c "$(curl -sSfL https://release.anza.xyz/v2.3.0/install)"
   ```

   then run `solana-keygen new` to create a keypair at the default location.

3. Install `Anchor`

   ```shell
   # Installing using Anchor version manager (avm)
   cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
   # Install anchor
   avm install 0.32.1
   ```

## Quickstart

Clone the repository and enter the source code directory.

```
git clone https://github.com/raydium-io/raydium-clmm
cd raydium-clmm
```

Build

```
anchor build
```

After building, the smart contract files are all located in the target directory.

Deploy

```
anchor deploy
```

Attention, check your configuration and confirm the environment you want to deploy.

## CLI transaction versions

The `open-position`, `swap` and `swap-v2` commands use legacy transactions by default.
To simulate a V1 transaction, append these flags to the command on a V1-capable RPC endpoint.

```sh
--simulate --v1-loaded-accounts-bytes 16777216 --v1-priority-fee-lamports 1000
```

The positive loaded account data limit selects V1. Choose a limit in bytes that covers the accounts loaded by the transaction. The optional fee is the total in lamports. Both formats request 1,400,000 compute units. Omitting `--simulate` submits the signed transaction.

# CPI

An example of calling clmm can be found [here](https://github.com/raydium-io/raydium-cpi-example/tree/master/clmm-cpi)

# License

The source code is [licensed](https://github.com/raydium-io/raydium-clmm/blob/master/LICENSE) under Apache 2.0.
