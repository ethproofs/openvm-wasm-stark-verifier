// WASM bindings for the OpenVM STARK verifier
use verify_stark::{verify_vm_stark_proof, vk::VmStarkVerifyingKey};
use wasm_bindgen::prelude::*;

// Helper macro for console logging - must be defined early
#[allow(unused_macros)]
macro_rules! console_log {
    ($($t:tt)*) => (log_to_console(&format!($($t)*)))
}

// Set up panic hook for better error messages
#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

/// Verify an OpenVM STARK proof
///
/// # Arguments
/// * `proof_bytes` - The serialized proof data
/// * `vk_bytes` - The serialized verification key (bitcode format)
///
/// # Returns
/// * `Result<bool, JsValue>` - Ok(true) if proof is valid, Ok(false) if invalid, Err for errors
#[wasm_bindgen]
pub fn verify_stark(proof_bytes: &[u8], vk_bytes: &[u8]) -> Result<bool, JsValue> {
    console_log!(
        "verify_stark called with proof_bytes.len()={}, vk_bytes.len()={}",
        proof_bytes.len(),
        vk_bytes.len()
    );

    let vk: VmStarkVerifyingKey = match bitcode::deserialize::<VmStarkVerifyingKey>(&vk_bytes) {
        Ok(key) => key,
        Err(e) => {
            let error_msg = format!("Failed to deserialize verification key: {}", e);
            return Err(JsValue::from_str(&error_msg));
        }
    };

    match verify_vm_stark_proof(&vk, proof_bytes) {
        Ok(()) => {
            console_log!("OpenVM verification succeeded");
            Ok(true)
        }
        Err(e) => {
            console_log!("OpenVM verification failed: {}", e);
            Ok(false)
        }
    }
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

fn log_to_console(message: &str) {
    log(message);
}
