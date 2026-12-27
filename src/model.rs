//! Safe access to the pinned libtrModern C ABI.
use std::{
    ffi::{CStr, c_char, c_int},
    mem::MaybeUninit,
    str,
};

include!(concat!(env!("OUT_DIR"), "/model_constants.rs"));

#[repr(C)]
struct ParamDesc {
    path_offset: u32,
    path_length: u16,
    access: u8,
    type_id: u8,
}
const _: () = assert!(size_of::<ParamDesc>() == 8);

#[repr(C)]
struct Message {
    rpc: c_int,
    id: [c_char; 64],
    names: [*const c_char; 64],
    name_lens: [usize; 64],
    name_count: usize,
}

unsafe extern "C" {
    static trm_compact_params: [ParamDesc; PARAM_COUNT];
    static trm_path_pool: [u8; POOL_BYTES];
    fn trmodern_version() -> *const c_char;
    fn trmodern_codec_version() -> c_int;
    fn trm_codec_parse(xml: *const c_char, len: usize, out: *mut Message) -> c_int;
}

pub fn version() -> &'static str {
    // SAFETY: libtrModern documents this as a static NUL-terminated version string.
    unsafe { CStr::from_ptr(trmodern_version()) }
        .to_str()
        .expect("valid C version")
}

pub fn codec_version() -> i32 {
    // SAFETY: function is argument-free and returns an integer version.
    unsafe { trmodern_codec_version() }
}

pub fn parameter_paths() -> Result<Vec<&'static str>, String> {
    // SAFETY: linked immutable arrays have sizes generated from the pinned C header.
    let (desc, pool) = unsafe { (&trm_compact_params, &trm_path_pool) };
    desc.iter()
        .map(|p| {
            let start = p.path_offset as usize;
            let end = start
                .checked_add(p.path_length as usize)
                .ok_or("offset overflow")?;
            if pool.get(end) != Some(&0) {
                return Err("invalid C path terminator".to_owned());
            }
            let bytes = pool.get(start..end).ok_or("invalid C path offsets")?;
            str::from_utf8(bytes).map_err(|e| e.to_string())
        })
        .collect()
}

pub fn verify_inform_response(xml: &[u8], expected_id: &str) -> Result<(), String> {
    let mut msg = MaybeUninit::<Message>::uninit();
    // SAFETY: input is valid for len bytes; output is writable. Borrowed C name slices
    // are never used; C zeroes and initializes the message on success.
    let rc = unsafe { trm_codec_parse(xml.as_ptr().cast(), xml.len(), msg.as_mut_ptr()) };
    if rc != 0 {
        return Err("libtrModern rejected CWMP envelope".into());
    }
    let msg = unsafe { msg.assume_init() };
    if msg.rpc != 2 {
        return Err(format!("expected InformResponse, got RPC {}", msg.rpc));
    }
    let bytes: Vec<u8> = msg
        .id
        .iter()
        .map(|&c| c as u8)
        .take_while(|&b| b != 0)
        .collect();
    if bytes != expected_id.as_bytes() {
        return Err("CWMP response ID mismatch".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn actual_c_model_is_sorted_and_complete() {
        let p = parameter_paths().unwrap();
        assert_eq!(p.len(), 3832);
        assert!(p.windows(2).all(|x| x[0] < x[1]));
        assert!(p.iter().all(|s| !s.is_empty()));
        assert!(p.contains(&"Device.DeviceInfo.SerialNumber"));
        assert_eq!(version(), "0.2.1");
        assert_eq!(codec_version(), 1);
    }
    #[test]
    fn verify_rpc_type_and_id() {
        let xml = b"<soap:Envelope><soap:Header><cwmp:ID>123</cwmp:ID></soap:Header><soap:Body><cwmp:InformResponse/></soap:Body></soap:Envelope>";
        assert!(verify_inform_response(xml, "123").is_ok());
        assert!(verify_inform_response(xml, "wrong").is_err());
        assert!(verify_inform_response(b"<broken", "123").is_err());
        let wrong = b"<soap:Envelope><soap:Header><cwmp:ID>123</cwmp:ID></soap:Header><soap:Body><cwmp:Inform/></soap:Body></soap:Envelope>";
        assert!(verify_inform_response(wrong, "123").is_err());
    }
}
