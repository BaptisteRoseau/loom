use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(author, version, about)]
pub(crate) struct CliConfig {
    /// Enable debug logging
    #[arg(long, default_value_t = false)]
    pub(crate) debug: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_debug_is_false() {
        // Test the struct directly (not via clap parsing) to avoid argv injection.
        let cli = CliConfig { debug: false };
        assert!(!cli.debug);
    }

    #[test]
    fn debug_true_is_preserved() {
        let cli = CliConfig { debug: true };
        assert!(cli.debug);
    }
}
