/// Override at compile time for a physical TV on your LAN:
/// MYSTIFY_TV_PROBE_API_URL=http://192.168.1.20:3000/hello
pub const API_URL: &str = match option_env!("MYSTIFY_TV_PROBE_API_URL") {
    Some(value) => value,
    // 10.0.2.2 is the host machine from the Android Emulator. A physical TV
    // needs the computer's LAN IP; see the README.
    None => "http://10.0.2.2:3000/hello",
};
