use clap::builder::StyledStr;
use clap::error::{ErrorFormatter, ErrorKind};

/// Localizes clap's help/version output.
///
/// clap renders [`ErrorKind::DisplayHelp`], [`ErrorKind::DisplayVersion`] and
/// [`ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand`] eagerly into the
/// error message and never dispatches them to a custom [`ErrorFormatter`]
/// (see `Error::formatted`). Therefore:
///
/// - long texts (command about / argument help) are localized while the
///   `Command` is built, before clap wraps them (see `model::cmd_text`);
/// - the remaining static fragments (headings and the auto-generated help
///   flags' descriptions) are replaced after rendering via
///   [`localize_static`].
///
/// Dynamic error kinds keep using `ClapI18nRichFormatter`, which clap does
/// dispatch to because their messages are not pre-rendered.
pub struct ClapI18nMessageFormatter;

impl ClapI18nMessageFormatter {
  /// Print the localized message to stdout/stderr and exit, mirroring
  /// `clap::error::Error::exit`.
  pub fn exit(error: &clap::error::Error<Self>) -> ! {
    use std::io::Write as _;

    let content = Self::format_error(error).ansi().to_string();
    if error.use_stderr() {
      let mut stream = anstream::stderr();
      let _ = stream.write_all(content.as_bytes());
      let _ = stream.flush();
    } else {
      let mut stream = anstream::stdout();
      let _ = stream.write_all(content.as_bytes());
      let _ = stream.flush();
    }
    std::process::exit(error.exit_code());
  }
}

impl ErrorFormatter for ClapI18nMessageFormatter {
  fn format_error(error: &clap::error::Error<Self>) -> StyledStr {
    match error.kind() {
      ErrorKind::DisplayHelp
      | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
      | ErrorKind::DisplayVersion => {
        StyledStr::from(localize_static(&error.render(), crate::i18n::t()))
      }
      // Dynamic errors are handled by `ClapI18nRichFormatter`; this branch is
      // only a defensive fallback. It must NOT call `error.render()`: when
      // the message is not pre-rendered that would recurse back into this
      // formatter and overflow the stack.
      kind => {
        let mut styled = StyledStr::new();
        if let Some(desc) = kind.as_str() {
          styled.push_str(desc);
        }
        styled
      }
    }
  }
}

/// Replace clap's hardcoded English help fragments with localized ones.
///
/// Order matters: longer strings are replaced before their prefixes (e.g.
/// "Print help" is a prefix of "Print help (see more with '--help')").
fn localize_static(styled: &StyledStr, i18n: &crate::i18n::I18n) -> String {
  let mut text = styled.ansi().to_string();
  for (en, key) in [
    ("Print help (see more with '--help')", "clap_help_arg_long_more"),
    ("Print help (see a summary with '-h')", "clap_help_arg_long_summary"),
    (
      "Print help for the subcommand(s)",
      "clap_help_subcommand_arg_help",
    ),
    (
      "Print this message or the help of the given subcommand(s)",
      "clap_help_subcommand_about",
    ),
    ("Print help", "clap_help_arg_help"),
    ("Print version", "clap_version_arg_help"),
    ("Usage:", "clap_usage_heading"),
    ("Arguments:", "clap_arguments_heading"),
    ("Options:", "clap_options_heading"),
    ("Commands:", "clap_commands_heading"),
  ] {
    text = text.replace(en, &i18n.get_message(key));
  }
  text
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::model::CliArgs;

  #[test]
  fn localize_static_zh_cn() {
    let i18n = crate::i18n::I18n::init_with_lang_id("zh-CN");
    let localized = localize_static(&CliArgs::command().render_help(), &i18n);

    assert!(localized.contains("用法:"), "{localized}");
    assert!(localized.contains("选项:"), "{localized}");
    assert!(localized.contains("命令:"), "{localized}");
    assert!(localized.contains("打印帮助信息"), "{localized}");
    assert!(!localized.contains("Usage:"), "{localized}");
    assert!(!localized.contains("Options:"), "{localized}");
    assert!(!localized.contains("Commands:"), "{localized}");
    assert!(!localized.contains("Print help"), "{localized}");
    assert!(!localized.contains("Print version"), "{localized}");

    // The root command has no positional arguments; check the
    // "Arguments:" heading on a subcommand's help instead.
    let localized = localize_static(
      &CliArgs::command()
        .find_subcommand_mut("install")
        .unwrap()
        .render_help(),
      &i18n,
    );
    assert!(localized.contains("参数:"), "{localized}");
    assert!(localized.contains("选项:"), "{localized}");
    assert!(!localized.contains("Arguments:"), "{localized}");
    assert!(!localized.contains("Options:"), "{localized}");
  }

  #[test]
  fn localize_static_en() {
    let i18n = crate::i18n::I18n::init_with_lang_id("en");
    let localized = localize_static(&CliArgs::command().render_help(), &i18n);

    assert!(localized.contains("Usage:"), "{localized}");
    assert!(localized.contains("Options:"), "{localized}");
    assert!(localized.contains("Commands:"), "{localized}");
    assert!(localized.contains("Print help"), "{localized}");
    assert!(localized.contains("Print version"), "{localized}");

    let localized = localize_static(
      &CliArgs::command()
        .find_subcommand_mut("install")
        .unwrap()
        .render_help(),
      &i18n,
    );
    assert!(localized.contains("Arguments:"), "{localized}");
    assert!(localized.contains("Options:"), "{localized}");
  }
}
