fn main() {
    if let Err(error) = mystify_tv_probe::run_desktop() {
        eprintln!("Mystify TV Probe failed: {error}");
        std::process::exit(1);
    }
}
