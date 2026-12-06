fn main() -> std::process::ExitCode {
    agent_sync_cli::run(std::env::args().collect(), &agent_sync_cli::Ctx::cli())
}
