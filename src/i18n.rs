use fluent::concurrent::FluentBundle;
use fluent::{FluentArgs, FluentResource};
use rust_embed::Embed;
use std::borrow::Cow;
use std::sync::OnceLock;
use unic_langid::LanguageIdentifier;
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
pub(crate) static I18N: OnceLock<I18n> = OnceLock::new();

pub(crate) fn t() -> &'static I18n {
  I18N.get_or_init(I18n::init)
}

#[derive(Embed)]
#[folder = "locales/"]
struct Asset;

pub struct FluentI18nProvider<T = FluentResource> {
  inner: FluentBundle<T>,
}

fn load_resource(lang_id: &LanguageIdentifier) -> Option<FluentResource> {
  let source = load_locale(lang_id);
  source.map(|source| FluentResource::try_new(source).unwrap())
}

impl FluentI18nProvider {
  /// Build a bundle for `lang_id`, falling back to the `en` resource when
  /// the language is unsupported or the identifier is malformed.
  pub fn init(lang_id: &str) -> Self {
    let lang_id: LanguageIdentifier =
      lang_id.parse().unwrap_or_else(|_| "en".parse().unwrap());
    if let Some(source) = load_resource(&lang_id) {
      let mut bundle = FluentBundle::new_concurrent(vec![lang_id.clone()]);
      bundle.add_resource(source).unwrap();
      log::debug!("add resource: {:?}", lang_id);
      return Self { inner: bundle };
    }

    log::debug!("no resource: {:?}, fallback to en", lang_id);
    let fallback: LanguageIdentifier = "en".parse().unwrap();
    let fr = load_resource(&fallback)
      .unwrap_or_else(|| panic!("fallback resource 'en' is missing"));
    let mut bundle = FluentBundle::new_concurrent(vec![fallback]);
    bundle.add_resource(fr).unwrap();
    Self { inner: bundle }
  }

  pub fn t(&self, key_id: &str, args: Option<&FluentArgs>) -> Cow<'_, str> {
    let p = self.inner.get_message(key_id).unwrap().value().unwrap();
    let mut errors = vec![];
    let o = self.inner.format_pattern(p, args, &mut errors);
    log::debug!("error: {:?}", errors);
    o
  }
}

fn load_locale(lang_id: &LanguageIdentifier) -> Option<String> {
  let file_name = if let Some(region) = lang_id.region {
    format!("{}-{}.ftl", lang_id.language, region)
  } else {
    format!("{}.ftl", lang_id.language)
  };
  // let path = Path::new("locales").join(file_name);
  // let Some(path) = path.to_str() else {
  //   return None;
  // };
  let file = Asset::get(&file_name);

  if let Some(file) = file {
    if let Ok(source) = std::str::from_utf8(&file.data) {
      Some(source.to_string())
    } else {
      None
    }
  } else {
    None
  }
}

pub struct I18n {
  inner: FluentI18nProvider,
}

impl I18n {
  pub fn init() -> Self {
    I18n {
      inner: FluentI18nProvider::init(&get_locale()),
    }
  }

  pub fn init_with_lang_id(lang_id: &str) -> Self {
    I18n {
      inner: FluentI18nProvider::init(lang_id),
    }
  }

  pub fn get_message(&self, key_id: &str) -> Cow<'_, str> {
    self.inner.t(key_id, None)
  }

  pub fn get_message_with_args(
    &self,
    key_id: &str,
    args: &FluentArgs,
  ) -> Cow<'_, str> {
    self.inner.t(key_id, Some(args))
  }
}

fn get_locale() -> String {
  let mut buf = [0u16; 85];
  let l =
    unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
  if l > 0 {
    String::from_utf16_lossy(&buf[0..l as usize])
      .trim_end_matches('\0')
      .to_string()
  } else {
    "en".to_string()
  }
}

/// Pre-scan raw CLI arguments for `-l/--lang_id` and initialize the global
/// [`I18N`] before the clap `Command` is built.
///
/// Building the command already localizes help texts via [`t`], which
/// initializes `I18N` from the system locale; a later assignment from
/// `from_arg_matches` would then be a no-op (`OnceLock`). Values that are
/// empty, "auto", or not a valid language identifier keep the system default.
pub fn init_i18n_from_cli<I>(args: I)
where
  I: IntoIterator,
  I::Item: AsRef<std::ffi::OsStr>,
{
  let mut args = args
    .into_iter()
    .map(|a| a.as_ref().to_string_lossy().into_owned())
    .collect::<Vec<_>>()
    .into_iter();
  // Skip argv[0] (the program name).
  args.next();

  let mut lang_id = None;
  while let Some(arg) = args.next() {
    if arg == "--" {
      break;
    }
    let value = if let Some(value) = arg.strip_prefix("--lang_id=") {
      Some(value.to_string())
    } else if arg == "--lang_id" {
      // `--lang_id zh-CN` — the value is the next argument.
      args.next()
    } else if let Some(value) = arg.strip_prefix("-l") {
      if value.is_empty() {
        // `-l zh-CN` — the value is the next argument.
        args.next()
      } else {
        // `-lzh-CN` — attached value.
        Some(value.to_string())
      }
    } else {
      None
    };
    if let Some(value) = value {
      // clap's `ArgAction::Set` keeps the last occurrence.
      lang_id = Some(value);
    }
  }

  if let Some(lang_id) = lang_id
    && !lang_id.is_empty()
    && lang_id != "auto"
  {
    let _ = I18N.set(I18n::init_with_lang_id(&lang_id));
  }
}
