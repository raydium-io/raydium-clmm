pub mod error;
pub mod instructions;
pub mod libraries;
pub mod states;
pub mod util;

use anchor_lang::prelude::*;
use core as core_;
use error::ErrorCode;
use instructions::*;
use states::*;

#[cfg(not(feature = "no-entrypoint"))]
solana_security_txt::security_txt! {
    name: "raydium-clmm",
    project_url: "https://raydium.io",
    contacts: "link:https://immunefi.com/bounty/raydium",
    policy: "https://immunefi.com/bounty/raydium",
    source_code: "https://github.com/raydium-io/raydium-clmm",
    preferred_languages: "en",
    auditors: "https://github.com/raydium-io/raydium-docs/blob/master/audit/OtterSec%20Q3%202022/Raydium%20concentrated%20liquidity%20(CLMM)%20program.pdf"
}

#[cfg(feature = "devnet")]
declare_id!("DRayAUgENGQBKVaX8owNhgzkEDyoHTGVEGHVJT1E9pfH");
#[cfg(not(feature = "devnet"))]
declare_id!("CAMMCzo5YL8w4VFF8KVHrK22GGUsp5VTaW7grrKgrWqK");

pub mod admin {
    #[cfg(not(feature = "localnet"))]
    use super::pubkey;
    use super::Pubkey;
    #[cfg(feature = "localnet")]
    pub const ID: Pubkey = Pubkey::from_str_const(env!(
        "CLMM_LOCALNET_ADMIN",
        "the `localnet` feature needs CLMM_LOCALNET_ADMIN=<admin pubkey> at build time (run `yarn test:local-admin`)"
    ));
    #[cfg(feature = "devnet")]
    pub const ID: Pubkey = pubkey!("DRayqG9RXYi8WHgWEmRQGrUWRWbhjYWYkCRJDd6JBBak");
    #[cfg(all(not(feature = "devnet"), not(feature = "localnet")))]
    pub const ID: Pubkey = pubkey!("GThUX1Atko4tqhN2NaiTazWSeFWMuiUvfFnyJyUghFMJ");
}

pub mod limit_order_admin {
    use super::{pubkey, Pubkey};
    #[cfg(feature = "devnet")]
    pub const ID: Pubkey = pubkey!("DRaypkxM96mjYYnqMmuYjsSL3stHxLf1CvYuTcqxUaav");
    #[cfg(not(feature = "devnet"))]
    pub const ID: Pubkey = pubkey!("Ray8HHtixhL9zvnokMyELCVGp622PDPJj96zcVC9RWp");
}

pub mod collect_lamports {
    use super::{pubkey, Pubkey};
    #[cfg(feature = "devnet")]
    pub const ID: Pubkey = pubkey!("DRay9ncC4JVKemPgT4FBaAV2wyTK21CUa7reZKgKdE9B");
    #[cfg(not(feature = "devnet"))]
    pub const ID: Pubkey = pubkey!("Ray9LdYRLXsHzL8pr3Ceahfiz8MsS2pZagzHo1ckdfJ");
}

pub mod fund_fee_owner {
    use super::{pubkey, Pubkey};
    #[cfg(feature = "devnet")]
    pub const ID: Pubkey = pubkey!("DRayDktajVnqaNPyuYATWmZXyiJkdXpmUPdBYEapgaLY");
    #[cfg(not(feature = "devnet"))]
    pub const ID: Pubkey = pubkey!("FundHfY8oo8J9KYGyfXFFuQCHe7Z1VBNmsj84eMcdYs4");
}

pub mod protocol_fee_owner {
    use super::{pubkey, Pubkey};
    #[cfg(feature = "devnet")]
    pub const ID: Pubkey = pubkey!("DRayDktajVnqaNPyuYATWmZXyiJkdXpmUPdBYEapgaLY");
    #[cfg(not(feature = "devnet"))]
    pub const ID: Pubkey = pubkey!("projjosVCPQH49d5em7VYS7fJZzaqKixqKtus7yk416");
}

#[program]
pub mod raydium_clmm {

    use super::*;

    // The configuration of AMM protocol, include trade fee and protocol fee
    /// # Arguments
    ///
    /// * `ctx` - The accounts needed by instruction.
    /// * `index` - The index of amm config, there may be multiple config.
    /// * `tick_spacing` - The tickspacing binding with config, cannot be changed.
    /// * `trade_fee_rate` - Trade fee rate, can be changed.
    /// * `protocol_fee_rate` - The rate of protocol fee within trade fee.
    /// * `fund_fee_rate` - The rate of fund fee within trade fee.
    /// * `limit_fee_rate` - The rate of limit order fee.
    ///
    pub fn create_amm_config(
        ctx: Context<CreateAmmConfig>,
        index: u16,
        tick_spacing: u16,
        trade_fee_rate: u32,
        protocol_fee_rate: u32,
        fund_fee_rate: u32,
    ) -> Result<()> {
        instructions::create_amm_config(
            ctx,
            index,
            tick_spacing,
            trade_fee_rate,
            protocol_fee_rate,
            fund_fee_rate,
        )
    }

    /// Create support token22 mint account which can create pool and send rewards while ignoring unsupported extensions.
    pub fn create_support_mint_associated(ctx: Context<CreateSupportMintAssociated>) -> Result<()> {
        instructions::create_support_mint_associated(ctx)
    }

    /// Updates the owner of the amm config
    /// Must be called by the current owner or admin
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `trade_fee_rate` - The new trade fee rate of amm config, be set when `param` is 0
    /// * `protocol_fee_rate` - The new protocol fee rate of amm config, be set when `param` is 1
    /// * `fund_fee_rate` - The new fund fee rate of amm config, be set when `param` is 2
    /// * `new_owner` - The config's new owner, be set when `param` is 3
    /// * `new_fund_owner` - The config's new fund owner, be set when `param` is 4
    /// * `limit_protocol_fee_rate` - The new limit protocol fee rate of amm config, be set when `param` is 5
    /// * `limit_fund_fee_rate` - The new limit fund fee rate of amm config, be set when `param` is 6
    /// * `param` - The value can be 0 | 1 | 2 | 3 | 4 | 5 | 6, otherwise will report an error
    ///
    pub fn update_amm_config(ctx: Context<UpdateAmmConfig>, param: u8, value: u32) -> Result<()> {
        instructions::update_amm_config(ctx, param, value)
    }

    /// Create dynamic fee config
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `index` - The index of dynamic fee config
    /// * `filter_period` - The period of filter
    /// * `decay_period` - The period of decay
    /// * `reduction_factor` - The reduction factor
    /// * `adaptive_fee_control_factor` - The adaptive fee control factor
    /// * `max_volatility_accumulator` - The max volatility accumulator
    /// * `tick_group_size` - The tick group size
    pub fn create_dynamic_fee_config(
        ctx: Context<CreateDynamicFeeConfig>,
        index: u16,
        filter_period: u16,
        decay_period: u16,
        reduction_factor: u16,
        dynamic_fee_control: u32,
        max_volatility_accumulator: u32,
    ) -> Result<()> {
        instructions::create_dynamic_fee_config(
            ctx,
            index,
            filter_period,
            decay_period,
            reduction_factor,
            dynamic_fee_control,
            max_volatility_accumulator,
        )
    }

    /// Updates the dynamic fee configuration constants.
    ///
    /// This function allows updating the parameters that control dynamic fee calculation,
    /// such as filter period, decay period, reduction factor, fee control factor, etc.
    /// Only the admin or the amm config owner can update these settings.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `filter_period` - Period that determines the high frequency trading time window (in seconds)
    /// * `decay_period` - Period that determines when the dynamic fee starts to decrease (in seconds)
    /// * `reduction_factor` - Dynamic fee rate decrement rate, used for volatility reference decay
    /// * `dynamic_fee_control` - Factor used to scale the dynamic fee component
    /// * `max_volatility_accumulator` - Maximum value for the volatility accumulator
    pub fn update_dynamic_fee_config(
        ctx: Context<UpdateDynamicFeeConfig>,
        filter_period: u16,
        decay_period: u16,
        reduction_factor: u16,
        dynamic_fee_control: u32,
        max_volatility_accumulator: u32,
    ) -> Result<()> {
        instructions::update_dynamic_fee_config(
            ctx,
            filter_period,
            decay_period,
            reduction_factor,
            dynamic_fee_control,
            max_volatility_accumulator,
        )
    }

    /// Close a support-mint-associated PDA and refund rent. Admin-only.
    pub fn close_support_mint_associated(ctx: Context<CloseSupportMintAssociated>) -> Result<()> {
        instructions::close_support_mint_associated(ctx)
    }

    /// Creates a pool for the given token pair and the initial price
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `sqrt_price_x64` - the initial sqrt price (amount_token_1 / amount_token_0) of the pool as a Q64.64
    /// Note: The open_time must be smaller than the current block_timestamp on chain.
    pub fn create_pool(
        ctx: Context<CreatePool>,
        sqrt_price_x64: u128,
        open_time: u64,
    ) -> Result<()> {
        instructions::create_pool(ctx, sqrt_price_x64, open_time)
    }

    /// Creates a pool for the given token pair with customizable parameters
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `customizable_params` - the customizable parameters
    ///
    pub fn create_customizable_pool<'info>(
        ctx: Context<'info, CreateCustomizablePool<'info>>,
        customizable_params: CreateCustomizableParams,
    ) -> Result<()> {
        instructions::create_customizable_pool(ctx, customizable_params)
    }

    /// Creates a pool for the given token pair with a client-supplied u16 seed
    /// index, allowing multiple pools per pair.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `customizable_params` - the customizable parameters
    /// * `seed_index` - non-zero u16 folded into the pool PDA seeds
    ///
    pub fn create_customizable_pool_v2(
        ctx: Context<CreateCustomizablePoolV2>,
        customizable_params: CreateCustomizableParams,
        seed_index: u16,
    ) -> Result<()> {
        instructions::create_customizable_pool_v2(ctx, customizable_params, seed_index)
    }

    /// Update pool status for given value
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `status` - The value of status
    ///
    pub fn update_pool_status(ctx: Context<UpdatePoolStatus>, status: u8) -> Result<()> {
        instructions::update_pool_status(ctx, status)
    }

    /// Creates an operation account for the program
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    ///
    pub fn create_operation_account(ctx: Context<CreateOperationAccount>) -> Result<()> {
        instructions::create_operation_account(ctx)
    }

    /// Update the operation account
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `param` - The value can be 0 | 1 | 2 | 3, otherwise will report an error
    /// * `keys`- update operation owner when the `param` is 0
    ///           remove operation owner when the `param` is 1
    ///           update whitelist mint when the `param` is 2
    ///           remove whitelist mint when the `param` is 3
    ///
    pub fn update_operation_account(
        ctx: Context<UpdateOperationAccount>,
        param: u8,
        keys: Vec<Pubkey>,
    ) -> Result<()> {
        instructions::update_operation_account(ctx, param, keys)
    }

    /// Transfer reward owner
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `new_owner` - new owner pubkey
    ///
    pub fn transfer_reward_owner<'info>(
        ctx: Context<'info, TransferRewardOwner<'info>>,
        new_owner: Pubkey,
    ) -> Result<()> {
        instructions::transfer_reward_owner(ctx, new_owner)
    }

    /// Initialize a reward info for a given pool and reward index
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `reward_index` - the index to reward info
    /// * `open_time` - reward open timestamp
    /// * `end_time` - reward end timestamp
    /// * `emissions_per_second_x64` - Token reward per second are earned per unit of liquidity.
    ///
    pub fn initialize_reward(
        ctx: Context<InitializeReward>,
        param: InitializeRewardParam,
    ) -> Result<()> {
        instructions::initialize_reward(ctx, param)
    }

    /// Collect remaining reward token for reward founder
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `reward_index` - the index to reward info
    ///
    pub fn collect_remaining_rewards(
        ctx: Context<CollectRemainingRewards>,
        reward_index: u8,
    ) -> Result<()> {
        instructions::collect_remaining_rewards(ctx, reward_index)
    }

    /// Update rewards info of the given pool, can be called for everyone
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    ///
    pub fn update_reward_infos<'info>(ctx: Context<'info, UpdateRewardInfos<'info>>) -> Result<()> {
        instructions::update_reward_infos(ctx)
    }

    /// Reset reward param, start a new reward cycle or extend the current cycle.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `reward_index` - The index of reward token in the pool.
    /// * `emissions_per_second_x64` - The per second emission reward, when extend the current cycle,
    ///    new value can't be less than old value
    /// * `open_time` - reward open timestamp, must be set when starting a new cycle
    /// * `end_time` - reward end timestamp
    ///
    pub fn set_reward_params<'info>(
        ctx: Context<'info, SetRewardParams<'info>>,
        reward_index: u8,
        emissions_per_second_x64: u128,
        open_time: u64,
        end_time: u64,
    ) -> Result<()> {
        instructions::set_reward_params(
            ctx,
            reward_index,
            emissions_per_second_x64,
            open_time,
            end_time,
        )
    }

    /// Collect the protocol fee accrued to the pool
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount_0_requested` - The maximum amount of token_0 to send, can be 0 to collect fees in only token_1
    /// * `amount_1_requested` - The maximum amount of token_1 to send, can be 0 to collect fees in only token_0
    ///
    pub fn collect_protocol_fee(
        ctx: Context<CollectProtocolFee>,
        amount_0_requested: u64,
        amount_1_requested: u64,
    ) -> Result<()> {
        instructions::collect_protocol_fee(ctx, amount_0_requested, amount_1_requested)
    }

    /// Collect the fund fee accrued to the pool
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount_0_requested` - The maximum amount of token_0 to send, can be 0 to collect fees in only token_1
    /// * `amount_1_requested` - The maximum amount of token_1 to send, can be 0 to collect fees in only token_0
    ///
    pub fn collect_fund_fee(
        ctx: Context<CollectFundFee>,
        amount_0_requested: u64,
        amount_1_requested: u64,
    ) -> Result<()> {
        instructions::collect_fund_fee(ctx, amount_0_requested, amount_1_requested)
    }

    /// #[deprecated(note = "Use `open_position_with_token22_nft` instead.")]
    /// Creates a new position wrapped in a NFT
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `tick_lower_index` - The low boundary of market
    /// * `tick_upper_index` - The upper boundary of market
    /// * `tick_array_lower_start_index` - The start index of tick array which includes tick low
    /// * `tick_array_upper_start_index` - The start index of tick array which includes tick upper
    /// * `liquidity` - The liquidity to be added
    /// * `amount_0_max` - The max amount of token_0 to spend, which serves as a slippage check
    /// * `amount_1_max` - The max amount of token_1 to spend, which serves as a slippage check
    ///
    pub fn open_position<'info>(
        ctx: Context<'info, OpenPosition<'info>>,
        tick_lower_index: i32,
        tick_upper_index: i32,
        tick_array_lower_start_index: i32,
        tick_array_upper_start_index: i32,
        liquidity: u128,
        amount_0_max: u64,
        amount_1_max: u64,
    ) -> Result<()> {
        instructions::open_position_v1(
            ctx,
            liquidity,
            amount_0_max,
            amount_1_max,
            tick_lower_index,
            tick_upper_index,
            tick_array_lower_start_index,
            tick_array_upper_start_index,
            true,
            None,
        )
    }

    /// #[deprecated(note = "Use `open_position_with_token22_nft` instead.")]
    /// Creates a new position wrapped in a NFT, support Token2022
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `tick_lower_index` - The low boundary of market
    /// * `tick_upper_index` - The upper boundary of market
    /// * `tick_array_lower_start_index` - The start index of tick array which includes tick low
    /// * `tick_array_upper_start_index` - The start index of tick array which includes tick upper
    /// * `liquidity` - The liquidity to be added, if zero, and the base_flag is specified, calculate liquidity base amount_0_max or amount_1_max according base_flag, otherwise open position with zero liquidity
    /// * `amount_0_max` - The max amount of token_0 to spend, which serves as a slippage check
    /// * `amount_1_max` - The max amount of token_1 to spend, which serves as a slippage check
    /// * `with_metadata` - The flag indicating whether to create NFT mint metadata
    /// * `base_flag` - if the liquidity specified as zero, true: calculate liquidity base amount_0_max otherwise base amount_1_max
    ///
    pub fn open_position_v2<'info>(
        ctx: Context<'info, OpenPositionV2<'info>>,
        tick_lower_index: i32,
        tick_upper_index: i32,
        tick_array_lower_start_index: i32,
        tick_array_upper_start_index: i32,
        liquidity: u128,
        amount_0_max: u64,
        amount_1_max: u64,
        with_metadata: bool,
        base_flag: Option<bool>,
    ) -> Result<()> {
        instructions::open_position_v2(
            ctx,
            liquidity,
            amount_0_max,
            amount_1_max,
            tick_lower_index,
            tick_upper_index,
            tick_array_lower_start_index,
            tick_array_upper_start_index,
            with_metadata,
            base_flag,
        )
    }

    /// Creates a new position wrapped in a Token2022 NFT without relying on metadata_program and metadata_account, reduce the cost for user to create a personal position.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `tick_lower_index` - The low boundary of market
    /// * `tick_upper_index` - The upper boundary of market
    /// * `tick_array_lower_start_index` - The start index of tick array which includes tick low
    /// * `tick_array_upper_start_index` - The start index of tick array which includes tick upper
    /// * `liquidity` - The liquidity to be added, if zero, and the base_flag is specified, calculate liquidity base amount_0_max or amount_1_max according base_flag, otherwise open position with zero liquidity
    /// * `amount_0_max` - The max amount of token_0 to spend, which serves as a slippage check
    /// * `amount_1_max` - The max amount of token_1 to spend, which serves as a slippage check
    /// * `with_metadata` - The flag indicating whether to create NFT mint metadata
    /// * `base_flag` - if the liquidity specified as zero, true: calculate liquidity base amount_0_max otherwise base amount_1_max
    ///
    pub fn open_position_with_token22_nft<'info>(
        ctx: Context<'info, OpenPositionWithToken22Nft<'info>>,
        tick_lower_index: i32,
        tick_upper_index: i32,
        tick_array_lower_start_index: i32,
        tick_array_upper_start_index: i32,
        liquidity: u128,
        amount_0_max: u64,
        amount_1_max: u64,
        with_metadata: bool,
        base_flag: Option<bool>,
    ) -> Result<()> {
        instructions::open_position_with_token22_nft(
            ctx,
            liquidity,
            amount_0_max,
            amount_1_max,
            tick_lower_index,
            tick_upper_index,
            tick_array_lower_start_index,
            tick_array_upper_start_index,
            with_metadata,
            base_flag,
        )
    }

    /// Close the user's position and NFT account. If the NFT mint belongs to token2022, it will also be closed and the funds returned to the NFT owner.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    ///
    pub fn close_position<'info>(ctx: Context<'info, ClosePosition<'info>>) -> Result<()> {
        instructions::close_position(ctx)
    }

    /// #[deprecated(note = "Use `increase_liquidity_v2` instead.")]
    /// Increases liquidity for an existing position, with amount paid by `payer`
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `liquidity` - The desired liquidity to be added, can't be zero
    /// * `amount_0_max` - The max amount of token_0 to spend, which serves as a slippage check
    /// * `amount_1_max` - The max amount of token_1 to spend, which serves as a slippage check
    ///
    pub fn increase_liquidity<'info>(
        ctx: Context<'info, IncreaseLiquidity<'info>>,
        liquidity: u128,
        amount_0_max: u64,
        amount_1_max: u64,
    ) -> Result<()> {
        require_gt!(liquidity, 0);
        instructions::increase_liquidity_v1(ctx, liquidity, amount_0_max, amount_1_max, None)
    }

    /// Increases liquidity for an existing position, with amount paid by `payer`, support Token2022
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `liquidity` - The desired liquidity to be added, if zero, calculate liquidity base amount_0 or amount_1 according base_flag
    /// * `amount_0_max` - The max amount of token_0 to spend, which serves as a slippage check
    /// * `amount_1_max` - The max amount of token_1 to spend, which serves as a slippage check
    /// * `base_flag` - must be specified if liquidity is zero, true: calculate liquidity base amount_0_max otherwise base amount_1_max
    ///
    pub fn increase_liquidity_v2<'info>(
        ctx: Context<'info, IncreaseLiquidityV2<'info>>,
        liquidity: u128,
        amount_0_max: u64,
        amount_1_max: u64,
        base_flag: Option<bool>,
    ) -> Result<()> {
        if liquidity == 0 {
            require!(base_flag.is_some(), ErrorCode::MissingBaseFlag);
        }
        instructions::increase_liquidity_v2(ctx, liquidity, amount_0_max, amount_1_max, base_flag)
    }

    /// #[deprecated(note = "Use `decrease_liquidity_v2` instead.")]
    /// Decreases liquidity for an existing position
    ///
    /// # Arguments
    ///
    /// * `ctx` -  The context of accounts
    /// * `liquidity` - The amount by which liquidity will be decreased
    /// * `amount_0_min` - The minimum amount of token_0 that should be accounted for the burned liquidity
    /// * `amount_1_min` - The minimum amount of token_1 that should be accounted for the burned liquidity
    ///
    pub fn decrease_liquidity<'info>(
        ctx: Context<'info, DecreaseLiquidity<'info>>,
        liquidity: u128,
        amount_0_min: u64,
        amount_1_min: u64,
    ) -> Result<()> {
        instructions::decrease_liquidity_v1(ctx, liquidity, amount_0_min, amount_1_min)
    }

    /// Decreases liquidity for an existing position, support Token2022
    ///
    /// # Arguments
    ///
    /// * `ctx` -  The context of accounts
    /// * `liquidity` - The amount by which liquidity will be decreased
    /// * `amount_0_min` - The minimum amount of token_0 that should be accounted for the burned liquidity
    /// * `amount_1_min` - The minimum amount of token_1 that should be accounted for the burned liquidity
    ///
    pub fn decrease_liquidity_v2<'info>(
        ctx: Context<'info, DecreaseLiquidityV2<'info>>,
        liquidity: u128,
        amount_0_min: u64,
        amount_1_min: u64,
    ) -> Result<()> {
        instructions::decrease_liquidity_v2(ctx, liquidity, amount_0_min, amount_1_min)
    }

    /// #[deprecated(note = "Use `swap_v2` instead.")]
    /// Swaps one token for as much as possible of another token across a single pool
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount` - Arranged in pairs with other_amount_threshold. (amount_in, amount_out_minimum) or (amount_out, amount_in_maximum)
    /// * `other_amount_threshold` - For slippage check
    /// * `sqrt_price_limit` - The Q64.64 sqrt price √P limit. If zero for one, the price cannot
    /// * `is_base_input` - swap base input or swap base output
    ///
    pub fn swap<'info>(
        ctx: Context<'info, SwapSingle<'info>>,
        amount: u64,
        other_amount_threshold: u64,
        sqrt_price_limit_x64: u128,
        is_base_input: bool,
    ) -> Result<()> {
        instructions::swap(
            ctx,
            amount,
            other_amount_threshold,
            sqrt_price_limit_x64,
            is_base_input,
        )
    }

    /// Swaps one token for as much as possible of another token across a single pool, support token program 2022
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount` - Arranged in pairs with other_amount_threshold. (amount_in, amount_out_minimum) or (amount_out, amount_in_maximum)
    /// * `other_amount_threshold` - For slippage check
    /// * `sqrt_price_limit` - The Q64.64 sqrt price √P limit. If zero for one, the price cannot
    /// * `is_base_input` - swap base input or swap base output
    ///
    pub fn swap_v2<'info>(
        ctx: Context<'info, SwapSingleV2<'info>>,
        amount: u64,
        other_amount_threshold: u64,
        sqrt_price_limit_x64: u128,
        is_base_input: bool,
    ) -> Result<()> {
        instructions::swap_v2(
            ctx,
            amount,
            other_amount_threshold,
            sqrt_price_limit_x64,
            is_base_input,
        )
    }

    /// Token collections
    ///
    /// A ruleset is an admin-defined admission rule (e.g. "standard non-mayhem pump.fun launch").
    /// Anyone may create a collection that points at a ruleset, and anyone may register a mint
    /// into a collection by supplying the accounts that prove the rule holds. Pools whose two mints
    /// are members of one collection gain the discounted `rebalance_swap_v2` path.

    /// Create an admission ruleset. Admin only.
    pub fn create_ruleset(
        ctx: Context<CreateRuleset>,
        index: u16,
        kind: u8,
        flags: u8,
        program_id: Pubkey,
    ) -> Result<()> {
        instructions::create_ruleset(ctx, index, kind, flags, program_id)
    }

    /// Update an admission ruleset. Admin only.
    pub fn update_ruleset(ctx: Context<UpdateRuleset>, kind: u8, flags: u8, program_id: Pubkey) -> Result<()> {
        instructions::update_ruleset(ctx, kind, flags, program_id)
    }

    /// Create a token collection bound to a ruleset. Permissionless.
    pub fn create_token_collection(
        ctx: Context<CreateTokenCollection>,
        index: u16,
        rebalance_fee_divisor: u32,
    ) -> Result<()> {
        instructions::create_token_collection(ctx, index, rebalance_fee_divisor)
    }

    /// Update a token collection. Collection authority only. param 0: divisor, 1: new authority.
    pub fn update_token_collection(ctx: Context<UpdateTokenCollection>, param: u8, value: u64) -> Result<()> {
        instructions::update_token_collection(ctx, param, value)
    }

    /// Register a mint into a collection after checking the ruleset against the proof accounts
    /// supplied as remaining accounts. Permissionless.
    pub fn register_collection_member<'info>(
        ctx: Context<'info, RegisterCollectionMember<'info>>,
    ) -> Result<()> {
        instructions::register_collection_member(ctx)
    }

    /// Set a member's value in the collection numeraire (1e9 == 1.0). Collection authority only.
    pub fn set_collection_member_rate(ctx: Context<SetCollectionMemberRate>, rate: u64) -> Result<()> {
        instructions::set_collection_member_rate(ctx, rate)
    }

    /// Re-read an LST member's rate from its stake pool (`Lst` rulesets). Permissionless.
    pub fn sync_member_rate(ctx: Context<SyncMemberRate>) -> Result<()> {
        instructions::sync_member_rate(ctx)
    }

    /// `swap_v2` at `trade_fee_rate / collection.rebalance_fee_divisor` for a pool whose mints are both
    /// members of one token collection. Only accepted if it moves `sqrt_price_x64` strictly
    /// closer to the target implied by the members' rates (see `states::collection`).
    ///
    /// # Arguments
    ///
    /// * `ctx` - swap_v2 accounts followed by `collection`, `input_member`, `output_member`
    /// * `amount`, `other_amount_threshold`, `sqrt_price_limit_x64`, `is_base_input` - as `swap_v2`
    pub fn rebalance_swap_v2<'info>(
        ctx: Context<'info, RebalanceSwapSingleV2<'info>>,
        amount: u64,
        other_amount_threshold: u64,
        sqrt_price_limit_x64: u128,
        is_base_input: bool,
    ) -> Result<()> {
        instructions::rebalance_swap_v2(
            ctx,
            amount,
            other_amount_threshold,
            sqrt_price_limit_x64,
            is_base_input,
        )
    }

    /// Collection pools
    ///
    /// A pair that contains a collection's quote mint can bind to that collection. Other members of
    /// the collection get their own vaults under the pool, and any two members (the pair's base token
    /// included) swap directly against each other inside the pool: `intra_swap`, priced by a
    /// StableSwap over the members' rate-normalised reserves. The pair's tick curve is unchanged.

    /// Bind a pair to a collection. Pool owner or admin. `amp` is the StableSwap amplification.
    pub fn init_pool_members(ctx: Context<InitPoolMembers>, amp: u64) -> Result<()> {
        instructions::init_pool_members(ctx, amp)
    }

    /// Add a collection member to the pool (creates its vault). Permissionless.
    pub fn add_pool_member(ctx: Context<AddPoolMember>) -> Result<()> {
        instructions::add_pool_member(ctx)
    }

    /// Swap member `from_index` for member `to_index` inside the pool.
    /// Remaining accounts: for every member k, `[member vault k, CollectionMember k]`.
    pub fn intra_swap<'info>(
        ctx: Context<'info, IntraSwap<'info>>,
        from_index: u8,
        to_index: u8,
        amount_in: u64,
        minimum_amount_out: u64,
    ) -> Result<()> {
        instructions::intra_swap(ctx, from_index, to_index, amount_in, minimum_amount_out)
    }

    /// Collect protocol (kind 0) or fund (kind 1) fees from a non-base member vault.
    pub fn collect_member_fees(ctx: Context<CollectMemberFees>, member_index: u8, kind: u8) -> Result<()> {
        instructions::collect_member_fees(ctx, member_index, kind)
    }

    /// Swap token for as much as possible of another token across the path provided, base input
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount_in` - Token amount to be swapped in
    /// * `amount_out_minimum` - Panic if output amount is below minimum amount. For slippage.
    ///
    pub fn swap_router_base_in<'info>(
        ctx: Context<'info, SwapRouterBaseIn<'info>>,
        amount_in: u64,
        amount_out_minimum: u64,
    ) -> Result<()> {
        instructions::swap_router_base_in(ctx, amount_in, amount_out_minimum)
    }

    /// The CLMM protocol decides to discard the protocol position account, which can reduce users' opening costs.
    /// After the original protocol position account is closed, the gas fee will be refunded to the user who created it.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    ///
    pub fn close_protocol_position<'info>(
        ctx: Context<'info, CloseProtocolPosition<'info>>,
    ) -> Result<()> {
        instructions::close_protocol_position(ctx)
    }

    /// Place a limit order
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `nonce_index` - The limit order nonce account index, used to create user's order nonce PDA account.
    /// * `zero_for_one` - The direction of the order, true: zero for one, false: one for zero
    /// * `tick_index` - The index of the tick
    /// * `amount` - The amount of the order
    /// * `with_metadata` - The flag indicating whether to create NFT mint metadata
    ///
    pub fn open_limit_order<'info>(
        ctx: Context<'info, OpenLimitOrder<'info>>,
        nonce_index: u8,
        zero_for_one: bool,
        tick_index: i32,
        amount: u64,
    ) -> Result<()> {
        instructions::open_limit_order(ctx, nonce_index, zero_for_one, tick_index, amount)
    }

    /// Increase a limit order
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount` - The increase amount of the order
    /// * `is_increase` - The direction of the order, true: increase, false: decrease
    ///
    pub fn increase_limit_order<'info>(
        ctx: Context<'info, IncreaseLimitOrder<'info>>,
        amount: u64,
    ) -> Result<()> {
        instructions::increase_limit_order(ctx, amount)
    }

    /// Decrease/Cancel a limit order
    /// First settle the filled portion of the order; only the remaining unfilled amount can be decreased.
    /// Even if the specified amount is very large, the decrease will not exceed the remaining unfilled order amount.
    /// It is recommended to call the `settle_limit_order` instruction before invoking this instruction to settle any filled portions of the order.
    /// Make sure to check your order's remaining unfilled amount.
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    /// * `amount` - The decrease amount of the order,
    /// * `amount_min` - The minimum amount of the order, which serves as a slippage check
    ///
    pub fn decrease_limit_order<'info>(
        ctx: Context<'info, DecreaseLimitOrder<'info>>,
        amount: u64,
        amount_min: u64,
    ) -> Result<()> {
        instructions::decrease_limit_order(ctx, amount, amount_min)
    }

    /// Settle a limit order
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    ///
    pub fn settle_limit_order<'info>(ctx: Context<'info, SettleLimitOrder<'info>>) -> Result<()> {
        instructions::settle_limit_order(ctx)
    }

    /// Close a limit order
    /// Closes the limit order account when unfilled amount is zero
    ///
    /// # Arguments
    ///
    /// * `ctx` - The context of accounts
    ///
    pub fn close_limit_order<'info>(ctx: Context<'info, CloseLimitOrder<'info>>) -> Result<()> {
        instructions::close_limit_order(ctx)
    }

    /// Collect excess lamports, including accounts for SPL tokens owned by authority and Program PDA accounts.
    pub fn collect_excess_lamports<'info>(
        ctx: Context<'info, CollectExcessLamports<'info>>,
    ) -> Result<()> {
        instructions::collect_excess_lamports(ctx)
    }
}
