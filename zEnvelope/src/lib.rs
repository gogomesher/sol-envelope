use borsh::{BorshDeserialize, BorshSerialize};
use solana_program::{
    account_info::{next_account_info, AccountInfo},
    entrypoint,
    entrypoint::ProgramResult,
    msg,
    program_error::ProgramError,
    pubkey::Pubkey,
    sysvar::{clock::Clock, Sysvar},
};
use spl_token::state::Account as TokenAccount;

// 1. 定义程序状态 (State)

/// 红包账户状态
#[derive(BorshSerialize, BorshDeserialize, Debug, Clone)]
pub struct Envelope {
    pub creator: Pubkey,        // 创建者地址
    pub password_hash: Vec<u8>, // 口令哈希
    pub token_type: u8,         // 代币类型: 1=SPL-Token, 2=NFT
    pub token_mint: Pubkey,     // 代币的 mint 地址
    pub token_amount: u64,      // SPL-Token / NFT(1) 的数量
    pub claimed: bool,          // 是否已被领取
    pub created_at: i64,        // 创建时间
    pub expires_at: i64,        // 过期时间
}

/// 全局配置账户状态
#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub struct Config {
    pub owner: Pubkey,          // 合约所有者
    pub verifier: Pubkey,       // 验证者地址
    pub next_envelope_id: u64,  // 下一个红包的ID
    pub envelope_validity: i64, // 红包有效期（秒）
    pub paused: bool,           // 合约是否暂停
}

// 2. 定义指令 (Instructions)

#[derive(BorshSerialize, BorshDeserialize, Debug)]
pub enum EnvelopeInstruction {
    /// 初始化合约
    /// 账户:
    /// 0. `[writable, signer]` 用于支付租金的账户
    /// 1. `[writable]` 全局配置账户 (PDA)
    /// 2. `[]` Rent Sysvar
    /// 3. `[]` System Program
    Initialize {
        verifier: Pubkey,
        envelope_validity: i64,
    },

    /// 创建 SPL-Token 红包
    /// 账户:
    /// 0. `[writable, signer]` 创建者账户
    /// 1. `[writable]` 创建者的代币账户
    /// 2. `[writable]` 红包金库代币账户 (PDA)
    /// 3. `[writable]` 红包状态账户 (PDA)
    /// 4. `[writable]` 全局配置账户 (PDA)
    /// 5. `[]` 代币的 Mint 地址
    /// 6. `[]` Token Program
    /// 7. `[]` System Program
    /// 8. `[]` Rent Sysvar
    /// 9. `[]` Clock Sysvar
    CreateSplTokenEnvelope {
        amount: u64,
        password_hash: Vec<u8>,
        envelope_id: u64,
    },
    // ... 其他指令 (创建NFT红包, 领取, 取回等) 将在后续实现
}

// 3. 程序入口点 (Entrypoint)

entrypoint!(process_instruction);

// 4. 指令处理器 (Processor)

pub fn process_instruction(
    program_id: &Pubkey,
    accounts: &[AccountInfo],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = EnvelopeInstruction::try_from_slice(instruction_data)?;

    match instruction {
        EnvelopeInstruction::Initialize {
            verifier,
            envelope_validity,
        } => {
            msg!("Instruction: Initialize");
            process_initialize(accounts, verifier, envelope_validity, program_id)
        }
        EnvelopeInstruction::CreateSplTokenEnvelope {
            amount,
            password_hash,
            envelope_id,
        } => {
            msg!("Instruction: CreateSplTokenEnvelope");
            process_create_spl_token_envelope(
                accounts,
                amount,
                password_hash,
                envelope_id,
                program_id,
            )
        }
    }
}

fn process_initialize(
    accounts: &[AccountInfo],
    verifier: Pubkey,
    envelope_validity: i64,
    program_id: &Pubkey,
) -> ProgramResult {
    let account_info_iter = &mut accounts.iter();
    let fee_payer = next_account_info(account_info_iter)?;
    let config_account = next_account_info(account_info_iter)?;

    // 检查所有权和签名
    if !fee_payer.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // 创建 Config 账户
    let (config_pda, _bump_seed) = Pubkey::find_program_address(&[b"config"], program_id);
    if config_pda != *config_account.key {
        return Err(ProgramError::InvalidAccountData);
    }

    let config = Config {
        owner: *fee_payer.key,
        verifier,
        next_envelope_id: 1,
        envelope_validity,
        paused: false,
    };

    config.serialize(&mut &mut config_account.data.borrow_mut()[..])?;

    Ok(())
}

fn process_create_spl_token_envelope(
    accounts: &[AccountInfo],
    amount: u64,
    password_hash: Vec<u8>,
    envelope_id: u64,
    program_id: &Pubkey,
) -> ProgramResult {
    let account_info_iter = &mut accounts.iter();
    let creator = next_account_info(account_info_iter)?;
    let creator_token_account = next_account_info(account_info_iter)?;
    let vault_token_account = next_account_info(account_info_iter)?;
    let envelope_account = next_account_info(account_info_iter)?;
    let config_account = next_account_info(account_info_iter)?;
    let token_mint = next_account_info(account_info_iter)?;
    let token_program = next_account_info(account_info_iter)?;

    if !creator.is_signer {
        return Err(ProgramError::MissingRequiredSignature);
    }

    // ... 此处省略了大量的验证和业务逻辑 ...
    // 这是一个简化的示例，仅用于演示结构

    let clock = Clock::get()?;
    let envelope = Envelope {
        creator: *creator.key,
        password_hash,
        token_type: 1, // 1 for SPL-Token
        token_mint: *token_mint.key,
        token_amount: amount,
        claimed: false,
        created_at: clock.unix_timestamp,
        expires_at: clock.unix_timestamp + 60, // 暂时设置为60秒过期
    };

    // 序列化状态到红包账户
    envelope.serialize(&mut &mut envelope_account.data.borrow_mut()[..])?;

    // TODO:
    // 1. 验证 Config 账户
    // 2. 检查合约是否暂停
    // 3. 验证 envelope_id 是否匹配 next_envelope_id
    // 4. 创建和初始化 envelope_account 和 vault_token_account (需要 System Program 和 Rent Sysvar)
    // 5. 调用 spl_token::instruction::transfer 将代币从创建者转移到金库
    // 6. 更新 next_envelope_id

    msg!("Envelope #{} created for {} tokens", envelope_id, amount);

    Ok(())
}
