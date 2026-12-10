fn main() {
    std::process::exit(bionet_host::cli::main_with_args(std::env::args().collect()));
}
