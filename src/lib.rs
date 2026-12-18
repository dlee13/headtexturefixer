#![no_std]
extern crate alloc;

use alloc::{
    alloc::{self as core_alloc, Layout},
    borrow::ToOwned as _,
    slice,
    string::String,
    vec,
    vec::Vec,
};

use base64::prelude::{BASE64_STANDARD_NO_PAD, BASE64_URL_SAFE_NO_PAD, Engine as _};
use serde::{Deserialize, Serialize};

#[cfg(all(not(target_feature = "atomics"), target_family = "wasm"))]
#[global_allocator]
static TALC: talc::wasm::WasmDynamicTalc = talc::wasm::new_wasm_dynamic_allocator();

#[cfg(target_family = "wasm")]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}

#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    unsafe { core_alloc::alloc(Layout::array::<u8>(len).expect("Layout error")) }
}

#[unsafe(no_mangle)]
pub extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    unsafe { core_alloc::dealloc(ptr, Layout::array::<u8>(len).expect("Layout error")) }
}

#[unsafe(no_mangle)]
pub extern "C" fn normalize_texture(ptr: *mut u8, len: usize) -> usize {
    let buffer = unsafe { slice::from_raw_parts_mut(ptr, len) };
    let output = strip(&buffer);
    buffer[..output.len()].copy_from_slice(&output);
    output.len()
}

fn strip(input: &[u8]) -> Vec<u8> {
    let mut vec = input.to_owned();
    vec.retain(|&byte| !(byte == b'=' || byte.is_ascii_whitespace()));
    re_encode(&vec).unwrap_or(vec)
}

fn re_encode(input: &[u8]) -> Result<Vec<u8>, ReEncodeError> {
    let decoded = BASE64_STANDARD_NO_PAD
        .decode(input)
        .map_err(|_| ReEncodeError::Base64)?;
    let structure: Property = serde_json::from_slice(&decoded).map_err(|_| ReEncodeError::Json)?;
    let json = serde_json::to_vec(&structure).map_err(|_| ReEncodeError::Json)?;
    let length = base64::encoded_len(json.len(), false).ok_or(ReEncodeError::Base64)?;
    let mut encoded = vec![u8::default(); length];
    let _ = BASE64_URL_SAFE_NO_PAD
        .encode_slice(json, &mut encoded)
        .map_err(|_| ReEncodeError::Base64)?;
    Result::Ok(encoded)
}

enum ReEncodeError {
    Base64,
    Json,
}

#[derive(Deserialize, Serialize)]
struct Property {
    #[serde(rename = "timestamp", skip)]
    _timestamp: u64,
    #[serde(rename = "profileId", skip)]
    _profile_id: String,
    #[serde(rename = "profileName", skip)]
    _profile_name: String,
    #[serde(rename = "signatureRequired", skip)]
    _signature_required: bool,
    textures: Textures,
}

#[derive(Deserialize, Serialize)]
struct Textures {
    #[serde(rename = "SKIN")]
    skin: Skin,
}

#[derive(Deserialize, Serialize)]
struct Skin {
    url: String,
    #[serde(rename = "metadata", skip)]
    _metadata: Metadata,
}

#[derive(Default, Deserialize, Serialize)]
struct Metadata {
    model: String,
}
