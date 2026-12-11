use alloy::primitives::{address, bytes, Address, Bytes, U256};
use revm::{
    bytecode::Bytecode,
    context::{Context, TxEnv},
    database::{CacheDB, EmptyDB},
    ExecuteEvm,
};
use revm::context_interface::result::ExecutionResult;

// Replace with the compiled hex output of your Yul object's `code` block
// (`solc --strict-assembly --bin hello.yul`).
fn sample_doubler_bytecode() -> Bytecode {
    // Example bytecode sequence reading calldata(0), doubling, storing at 0, returning 32 bytes
    let raw: Bytes = bytes!("60003560020260005260206000f3");
    Bytecode::new_raw(raw)
}

fn encode_u256_calldata(value: U256) -> Bytes {
    Bytes::from(value.to_be_bytes::<32>().to_vec())
}

fn decode_u256_output(output: &Bytes) -> Result<U256, String> {
    if output.len() < 32 {
        return Err(format!("expected at least 32 output bytes, got {}", output.len()));
    }
    Ok(U256::from_be_slice(&output[..32]))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let caller: Address = address!("0xf39Fd6e51aad88F6F4ce6aB8827279cffFb92266");
    let target: Address = address!("0x1000000000000000000000000000000000000001");

    // In-memory database with no external RPC required
    let mut db = CacheDB::new(EmptyDB::default());
    db.insert_account_info(
        target,
        revm::state::AccountInfo::from_bytecode(sample_doubler_bytecode()),
    );

    let input_val = U256::from(21);
    let calldata = encode_u256_calldata(input_val);

    let mut evm = Context::mainnet().with_db(db).build_mainnet();

    let tx = TxEnv::builder()
        .caller(caller)
        .call(target)
        .data(calldata)
        .build()
        .map_err(|e| format!("failed to build tx: {e:?}"))?;

    let result_and_state = evm.transact(tx)?;

    match result_and_state.result {
        ExecutionResult::Success {
            output, gas_used, ..
        } => {
            let returned = decode_u256_output(output.data())?;
            println!("input:    {input_val}");
            println!("output:   {returned}");
            println!("gas_used: {gas_used}");
        }
        ExecutionResult::Revert { output, gas_used } => {
            eprintln!("reverted (gas_used={gas_used}), output={output:?}");
        }
        ExecutionResult::Halt { reason, gas_used } => {
            eprintln!("halted ({reason:?}), gas_used={gas_used}");
        }
    }

    Ok(())
}