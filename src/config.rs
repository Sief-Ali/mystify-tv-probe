/// Override at compile time for a physical TV on your LAN:
/// MYSTIFY_TV_PROBE_API_URL=http://192.168.1.20:3000/hello
#[cfg(target_os = "android")]
const DEFAULT_API_URL: &str = "http://10.0.2.2:3000/hello";

#[cfg(not(target_os = "android"))]
const DEFAULT_API_URL: &str = "http://127.0.0.1:3000/hello";

pub const API_URL: &str = match option_env!("MYSTIFY_TV_PROBE_API_URL") {
    Some(value) => value,
    None => DEFAULT_API_URL,
};
