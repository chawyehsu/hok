use std::collections::HashMap;
use std::io::Read;
use std::ops::Deref;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use crate::error::{Error, Fallible};
use crate::internal;

/// Builder pattern for generating [`Config`].
pub struct ConfigBuilder {
    /// Path of the config file.
    ///
    /// default is [`default::config_path()`].
    path: PathBuf,
}

impl ConfigBuilder {
    pub fn new() -> ConfigBuilder {
        Self {
            path: default::config_path(),
        }
    }

    pub fn path<P: AsRef<Path>>(&mut self, path: P) -> ConfigBuilder {
        Self {
            path: path.as_ref().to_owned(),
        }
    }

    /// Load the config file from the config path.
    pub fn load(&self) -> Fallible<Config> {
        let mut buf = vec![];
        let path = self.path.clone();

        std::fs::File::open(&path)?.read_to_end(&mut buf)?;

        let inner = serde_json::from_slice(&buf)?;
        let config = Config { path, inner };
        Ok(config)
    }
}

/// Scoop Configuration representation.
///
/// **NOTE**: Not all fields are supported. For the purpose of not erasing unused
/// fields during serialization, they are implemented to be (de)serializable.
/// However, most of them are set to private and transparent during the whole
/// (de)serialization process.
#[derive(Clone, Debug)]
pub struct Config {
    /// The file path of this [`Config`].
    pub path: PathBuf,

    /// Inner config data.
    inner: ConfigInner,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct ConfigInner {
    #[serde(skip_serializing_if = "Option::is_none")]
    alias: Option<HashMap<String, String>>,

    #[serde(alias = "aria2_enabled")]
    #[serde(rename = "aria2-enabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_enabled: Option<bool>,

    #[serde(alias = "aria2_max_connection_per_server")]
    #[serde(rename = "aria2-max-connection-per-server")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_max_connection_per_server: Option<u32>,

    #[serde(alias = "aria2_min_split_size")]
    #[serde(rename = "aria2-min-split-size")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_min_split_size: Option<String>,

    #[serde(alias = "aria2_options")]
    #[serde(rename = "aria2-options")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_options: Option<String>,

    #[serde(alias = "aria2_retry_wait")]
    #[serde(rename = "aria2-retry-wait")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_retry_wait: Option<u32>,

    #[serde(alias = "aria2_split")]
    #[serde(rename = "aria2-split")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_split: Option<u32>,

    #[serde(alias = "aria2_warning_enabled")]
    #[serde(rename = "aria2-warning-enabled")]
    #[serde(skip_serializing_if = "Option::is_none")]
    aria2_warning_enabled: Option<bool>,

    #[serde(alias = "cachePath")]
    #[serde(default = "default::cache_path")]
    #[serde(skip_serializing_if = "default::is_default_cache_path")]
    cache_path: PathBuf,

    #[serde(skip_serializing_if = "Option::is_none")]
    cat_style: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    deafult_architecture: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    debug: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    force_update: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    gh_token: Option<String>,

    #[serde(alias = "globalPath")]
    #[serde(default = "default::global_path")]
    #[serde(skip_serializing_if = "default::is_default_global_path")]
    global_path: PathBuf,

    #[serde(skip_serializing_if = "Option::is_none")]
    ignore_running_processes: Option<bool>,

    #[serde(alias = "lastupdate")]
    #[serde(skip_serializing_if = "Option::is_none")]
    last_update: Option<String>,

    #[serde(alias = "manifest_review")]
    #[serde(skip_serializing_if = "Option::is_none")]
    show_manifest: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    use_isolated_path: Option<IsolatedPath>,

    #[serde(alias = "msiextract_use_lessmsi")]
    #[serde(skip_serializing_if = "Option::is_none")]
    use_lessmsi: Option<bool>,

    /// Use SQLite to cache manifests.
    ///
    /// This config was introduced in Scoop v0.5.0 (Jul, 2024)
    #[serde(skip_serializing_if = "Option::is_none")]
    use_sqlite_cache: Option<bool>,

    /// Disable `current` version junction creation.
    ///
    /// The 'current' version alias will not be used. Shims and shortcuts will
    /// point to specific version instead.
    ///
    /// This config was introduced in Jan, 2017 with the name `NO_JUNCTIONS`:
    /// https://github.com/ScoopInstaller/Scoop/commit/a14ffdb5
    ///
    /// It was renamed to `no_junction` in Aug, 2022 (later in release v0.3.0):
    /// https://github.com/ScoopInstaller/Scoop/pull/5116
    #[serde(alias = "no_junctions")]
    #[serde(skip_serializing_if = "Option::is_none")]
    no_junction: Option<bool>,

    /// A list of private hosts.
    ///
    /// # Note
    ///
    /// Array of private hosts that need additional authentication. For example,
    /// if you want to access a private GitHub repository, you need to add the
    /// host to this list with 'match' and 'headers' strings.
    ///
    /// This config was introduced in Feb, 2021:
    /// https://github.com/ScoopInstaller/Scoop/pull/4254
    #[serde(skip_serializing_if = "Option::is_none")]
    private_hosts: Option<Vec<PrivateHosts>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    proxy: Option<String>,

    #[serde(alias = "rootPath")]
    #[serde(default = "default::root_path")]
    #[serde(skip_serializing_if = "default::is_default_root_path")]
    root_path: PathBuf,

    #[serde(skip_serializing_if = "Option::is_none")]
    scoop_branch: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    scoop_repo: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    shim: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    show_update_log: Option<bool>,

    #[serde(alias = "7zipextract_use_external")]
    #[serde(skip_serializing_if = "Option::is_none")]
    use_external_7zip: Option<bool>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct PrivateHosts {
    /// A string defining the host to match.
    #[serde(rename = "match")]
    match_: String,

    /// A string defining HTTP headers.
    headers: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum IsolatedPath {
    /// boolean type of `use_isolated_path`
    Boolean(bool),

    /// string type of `use_isolated_path` indicating the environment variable name
    Named(String),
}

impl FromStr for IsolatedPath {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.to_ascii_lowercase();

        // `=` is not a valid character in environment variable names
        // ref: https://learn.microsoft.com/en-us/windows/win32/procthread/environment-variables
        if s.contains('=') {
            return Err(Error::ConfigValueInvalid(s));
        }

        match s.as_str() {
            "true" => Ok(IsolatedPath::Boolean(true)),
            "false" => Ok(IsolatedPath::Boolean(false)),
            _ => Ok(IsolatedPath::Named(s)),
        }
    }
}

impl Config {
    /// Initialize the config with default values.
    ///
    /// This function will try to write the default config to the default path,
    /// located in the XDG_CONFIG_HOME directory.
    pub(crate) fn init() -> Config {
        let config = Config::default();
        // try to write the default config to the default path, error is ignored
        let _ = internal::fs::write_json(default::config_path(), &config.inner);
        config
    }

    /// Get the `cache` directory of Scoop.
    #[inline]
    pub fn cache_path(&self) -> &Path {
        self.cache_path.as_path()
    }

    /// Get the root directory of Scoop.
    ///
    /// This is the root directory of a Scoop installation, by default the value
    /// is `$HOME/scoop`. It may be changed by setting the `SCOOP` environment
    /// variable.
    #[inline]
    pub fn root_path(&self) -> &Path {
        self.root_path.as_path()
    }

    /// Get the `no_junction` config.
    #[inline]
    pub fn no_junction(&self) -> bool {
        self.no_junction.unwrap_or_default()
    }

    /// Get the `proxy` config.
    #[inline]
    pub fn proxy(&self) -> Option<&str> {
        self.proxy.as_deref()
    }

    /// Get the `cat_style` config.
    #[inline]
    pub fn cat_style(&self) -> &str {
        self.cat_style.as_deref().unwrap_or_default()
    }

    /// Get the `use_isoloated_path` config.
    #[inline]
    pub fn use_isolated_path(&self) -> Option<&IsolatedPath> {
        self.use_isolated_path.as_ref()
    }

    /// Update config key with new value.
    pub(crate) fn set(&mut self, key: &str, value: &str) -> Fallible<()> {
        let is_unset = value.is_empty();
        match key {
            "use_external_7zip" => match is_unset {
                true => self.inner.use_external_7zip = None,
                false => match value.parse::<bool>() {
                    Ok(value) => self.inner.use_external_7zip = Some(value),
                    Err(_) => return Err(Error::ConfigValueInvalid(value.to_owned())),
                },
            },
            "aria2_enabled" | "aria2-enabled" => match is_unset {
                true => self.inner.aria2_enabled = None,
                false => match value.parse::<bool>() {
                    Ok(value) => self.inner.aria2_enabled = Some(value),
                    Err(_) => return Err(Error::ConfigValueInvalid(value.to_owned())),
                },
            },
            "cat_style" => {
                self.inner.cat_style = match is_unset {
                    true => None,
                    false => Some(value.to_string()),
                }
            }
            "gh_token" => {
                self.inner.gh_token = match is_unset {
                    true => None,
                    false => Some(value.to_string()),
                }
            }
            "last_update" => {
                self.inner.last_update = match is_unset {
                    true => None,
                    false => Some(value.to_string()),
                }
            }
            "use_isolated_path" => match is_unset {
                true => self.inner.use_isolated_path = None,
                false => match value.parse::<IsolatedPath>() {
                    Ok(value) => self.inner.use_isolated_path = Some(value),
                    Err(_) => return Err(Error::ConfigValueInvalid(value.to_owned())),
                },
            },
            "use_lessmsi" => match is_unset {
                true => self.inner.use_lessmsi = None,
                false => match value.parse::<bool>() {
                    Ok(value) => self.inner.use_lessmsi = Some(value),
                    Err(_) => return Err(Error::ConfigValueInvalid(value.to_owned())),
                },
            },
            "use_sqlite_cache" => match is_unset {
                true => self.inner.use_sqlite_cache = None,
                false => match value.parse::<bool>() {
                    Ok(value) => self.inner.use_sqlite_cache = Some(value),
                    Err(_) => return Err(Error::ConfigValueInvalid(value.to_owned())),
                },
            },
            "proxy" => match value {
                "" | "none" => self.inner.proxy = None,
                _ => self.inner.proxy = Some(value.to_string()),
            },
            key => return Err(Error::ConfigKeyInvalid(key.to_owned())),
        }

        self.commit()
    }

    /// Commit config changes and save to the config file
    pub(crate) fn commit(&self) -> Fallible<()> {
        internal::fs::write_json(&self.path, &self.inner)
    }

    /// Pretty print the config
    pub(crate) fn pretty(&self) -> Fallible<String> {
        Ok(serde_json::to_string_pretty(&self.inner)?)
    }

    /// Get the path of the `last_update` marker file.
    ///
    /// The marker in the Scoop root wins when it exists (opt-in, for portable
    /// mode), otherwise the marker lives in the system temporary directory.
    #[inline]
    pub(crate) fn lastupdate_file(&self) -> PathBuf {
        resolve_lastupdate_file(self.root_path(), &std::env::temp_dir())
    }

    /// Read the last update timestamp.
    ///
    /// The legacy config key, when present, always wins. Otherwise the
    /// timestamp is read from the marker file.
    pub(crate) fn get_lastupdate(&self) -> Option<String> {
        self.get_lastupdate_in(&self.lastupdate_file())
    }

    fn get_lastupdate_in(&self, file: &Path) -> Option<String> {
        if let Some(legacy) = self.inner.last_update.as_ref() {
            return Some(legacy.clone());
        }
        std::fs::read_to_string(file)
            .ok()
            .map(|content| content.trim().to_owned())
    }

    /// Persist the last update timestamp.
    ///
    /// When the legacy config key is present it is updated in `config.json`,
    /// preserving the old behavior. Otherwise the timestamp is written to the
    /// marker file, leaving the config untouched. Removal of the legacy key
    /// (`scoop config rm last_update`) opts into marker mode.
    pub(crate) fn set_lastupdate(&mut self, time: &str) -> Fallible<()> {
        let file = self.lastupdate_file();
        self.set_lastupdate_in(&file, time)
    }

    fn set_lastupdate_in(&mut self, file: &Path, time: &str) -> Fallible<()> {
        if self.inner.last_update.is_some() {
            return self.set("last_update", time);
        }

        // Best effort: skip persisting on failure (e.g. no write access to the
        // root marker).
        let _ = std::fs::write(file, time);
        Ok(())
    }
}

/// Resolve the `last_update` marker file for the given Scoop root and temp dir.
fn resolve_lastupdate_file(root: &Path, temp_dir: &Path) -> PathBuf {
    let root_marker = root.join("lastupdate");
    if root_marker.exists() {
        return root_marker;
    }
    temp_dir.join("scoop_lastupdate")
}

impl Default for Config {
    fn default() -> Self {
        let inner = ConfigInner {
            alias: Default::default(),
            aria2_enabled: Default::default(),
            aria2_max_connection_per_server: Default::default(),
            aria2_min_split_size: Default::default(),
            aria2_options: Default::default(),
            aria2_retry_wait: Default::default(),
            aria2_split: Default::default(),
            aria2_warning_enabled: Default::default(),
            // default_cache_path: default::cache_path(),
            cache_path: default::cache_path(),
            cat_style: Default::default(),
            deafult_architecture: Default::default(),
            debug: Default::default(),
            force_update: Default::default(),
            gh_token: Default::default(),
            // default_global_path: default::global_path(),
            global_path: default::global_path(),
            ignore_running_processes: Default::default(),
            last_update: Default::default(),
            show_manifest: Default::default(),
            use_isolated_path: Default::default(),
            use_lessmsi: Default::default(),
            use_sqlite_cache: Default::default(),
            no_junction: Default::default(),
            private_hosts: Default::default(),
            proxy: Default::default(),
            // default_root_path: default::root_path(),
            root_path: default::root_path(),
            scoop_branch: Default::default(),
            scoop_repo: Default::default(),
            shim: Default::default(),
            show_update_log: Default::default(),
            use_external_7zip: Default::default(),
        };
        Config {
            path: default::config_path(),
            inner,
        }
    }
}

impl Deref for Config {
    type Target = ConfigInner;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

/// Get a list of possible config paths.
///
/// There are 3 possible locations for the `config.json` file:
///   1) Side-by-side with the real executable (symlink resolved);
///   2) Located in the `root` directory of Scoop;
///   3) Located in the XDG_CONFIG_HOME directory.
pub(crate) fn possible_config_paths() -> Vec<PathBuf> {
    let mut ret = vec![];

    if let Ok(exe_path) = std::env::current_exe()
        && let Ok(metadata) = std::fs::symlink_metadata(&exe_path)
    {
        let is_symlink = metadata.is_symlink();
        let mut path = exe_path.clone();

        if is_symlink {
            // since the executable is a symlink, we can use `read_link`
            // to get the real path of the executable
            if let Ok(real_path) = std::fs::read_link(&exe_path) {
                path = real_path;
            }
        }

        path.pop();
        path.push("config.json");

        // 1) config.json side-by-side with the real executable
        ret.push(path.clone());

        // this pop is ok, it removes `config.json` we just pushed
        // <app>\<current>\<app_name>\apps\<root> (in theory)
        //       ^^^^^^^^^
        path.pop();
        // <app>\<current>\<app_name>\apps\<root> (in theory)
        //                 ^^^^^^^^^^
        if path.pop() {
            // <app>\<current>\<app_name>\apps\<root> (in theory)
            //                            ^^^^
            if path.pop() {
                let check = internal::path::leaf(&path)
                    .map(|n| n == "apps")
                    .unwrap_or_default();
                // <app>\<current>\<app_name>\apps\<root> (in theory)
                //                                 ^^^^^
                if check && path.pop() {
                    path.push("config.json");

                    // 2) config.json located in the `root` directory of
                    // Scoop, i.e., the portable config.json
                    ret.push(path);
                }
            }
        }
    }

    // 3) config.json located in the XDG_CONFIG_HOME directory, i.e.,
    // `~/.config/scoop/config.json`
    ret.push(default::config_path());

    ret
}

/// This private module contains functions of constructing default paths used
/// to create the default Scoop `Config`, with system's environment variables.
mod default {
    use std::path::{Path, PathBuf};

    use crate::internal::path::normalize_path;

    /// Join the given `path` to `$HOME` and return a new [`PathBuf`].
    #[inline]
    fn home_join<P: AsRef<Path>>(path: P) -> PathBuf {
        dirs::home_dir().map(|p| p.join(path.as_ref())).unwrap()
    }

    /// Get the default Scoop config path: `$HOME/.config/scoop/config.json`.
    #[inline]
    pub(super) fn config_path() -> PathBuf {
        normalize_path(home_join(".config/scoop/config.json"))
    }

    /// Get the default Scoop root path.
    #[inline]
    pub(super) fn root_path() -> PathBuf {
        let path = if let Some(path) = std::env::var_os("SCOOP") {
            PathBuf::from(path)
        } else {
            home_join("scoop")
        };

        normalize_path(path)
    }

    /// Get the default Scoop cache path.
    #[inline]
    pub(super) fn cache_path() -> PathBuf {
        let path = if let Some(path) = std::env::var_os("SCOOP_CACHE") {
            PathBuf::from(path)
        } else {
            root_path().join("cache")
        };

        normalize_path(path)
    }

    /// Get the default Scoop global path.
    #[inline]
    pub(super) fn global_path() -> PathBuf {
        let path = if let Some(path) = std::env::var_os("SCOOP_GLOBAL") {
            return PathBuf::from(path);
        } else {
            std::env::var_os("ProgramData")
                .map(PathBuf::from)
                .map(|p| p.join("scoop"))
                .unwrap_or(PathBuf::from("C:/ProgramData/scoop"))
        };

        normalize_path(path)
    }

    /// Check if the given `path` is equal to the `default` one.
    #[inline]
    fn is_default(default: &Path, path: &Path) -> bool {
        path.eq(default)
    }

    /// Check if the given `path` is equal to the `default` Scoop root path.
    #[inline]
    pub(super) fn is_default_root_path<P: AsRef<Path>>(path: P) -> bool {
        is_default(root_path().as_path(), path.as_ref())
    }

    /// Check if the given `path` is equal to the `default` Scoop cache path.
    #[inline]
    pub(super) fn is_default_cache_path<P: AsRef<Path>>(path: P) -> bool {
        is_default(cache_path().as_path(), path.as_ref())
    }

    /// Check if the given `path` is equal to the `default` Scoop global path.
    #[inline]
    pub(super) fn is_default_global_path<P: AsRef<Path>>(path: P) -> bool {
        is_default(global_path().as_path(), path.as_ref())
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    const STAMP: &str = "2026-01-16T12:34:56.7890000+08:00";
    const LEGACY_STAMP: &str = "2020-01-01T00:00:00.0000000+00:00";

    fn config_at(root: &Path, path: &Path) -> Config {
        Config {
            path: path.to_owned(),
            inner: serde_json::from_value(serde_json::json!({
                "root_path": root.to_string_lossy(),
            }))
            .unwrap(),
        }
    }

    #[test]
    fn lastupdate_file_defaults_to_the_temp_dir() {
        let scratch = TempDir::new().unwrap();
        let file =
            resolve_lastupdate_file(&scratch.path().join("root"), &scratch.path().join("temp"));
        assert_eq!(file, scratch.path().join("temp/scoop_lastupdate"));
    }

    #[test]
    fn lastupdate_file_prefers_the_root_marker() {
        let scratch = TempDir::new().unwrap();
        let root = scratch.path().join("root");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("lastupdate"), "").unwrap();

        let file = resolve_lastupdate_file(&root, &scratch.path().join("temp"));
        assert_eq!(file, root.join("lastupdate"));
    }

    #[test]
    fn timestamp_round_trips_through_the_marker() {
        let scratch = TempDir::new().unwrap();
        let config_path = scratch.path().join("config.json");
        let marker = scratch.path().join("temp/scoop_lastupdate");
        std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
        let mut config = config_at(&scratch.path().join("root"), &config_path);

        config.set_lastupdate_in(&marker, STAMP).unwrap();

        assert_eq!(config.get_lastupdate_in(&marker).as_deref(), Some(STAMP));
        assert_eq!(std::fs::read_to_string(&marker).unwrap(), STAMP);
        assert!(!config_path.exists());
    }

    #[test]
    fn marker_content_is_trimmed_when_read() {
        let scratch = TempDir::new().unwrap();
        let config = config_at(
            &scratch.path().join("root"),
            &scratch.path().join("config.json"),
        );
        let marker = scratch.path().join("scoop_lastupdate");
        std::fs::write(&marker, format!("{STAMP}\n")).unwrap();

        assert_eq!(config.get_lastupdate_in(&marker).as_deref(), Some(STAMP));
    }

    #[test]
    fn public_setter_writes_the_root_marker() {
        let scratch = TempDir::new().unwrap();
        let root = scratch.path().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let root_marker = root.join("lastupdate");
        std::fs::write(&root_marker, "").unwrap();
        let config_path = scratch.path().join("config.json");
        let mut config = config_at(&root, &config_path);

        config.set_lastupdate(STAMP).unwrap();

        assert_eq!(std::fs::read_to_string(&root_marker).unwrap(), STAMP);
        assert_eq!(config.get_lastupdate().as_deref(), Some(STAMP));
        assert!(!config_path.exists());
    }

    #[test]
    fn legacy_config_key_wins_and_is_updated_in_place() {
        let scratch = TempDir::new().unwrap();
        let config_path = scratch.path().join("config.json");
        let mut config = config_at(&scratch.path().join("root"), &config_path);
        config.inner.last_update = Some(LEGACY_STAMP.to_owned());
        let marker = scratch.path().join("scoop_lastupdate");

        assert_eq!(
            config.get_lastupdate_in(&marker).as_deref(),
            Some(LEGACY_STAMP)
        );

        config.set_lastupdate_in(&marker, STAMP).unwrap();

        assert_eq!(config.inner.last_update.as_deref(), Some(STAMP));
        assert_eq!(config.get_lastupdate_in(&marker).as_deref(), Some(STAMP));
        assert!(!marker.exists());
        assert!(config_path.exists());
    }

    #[test]
    fn removing_the_legacy_key_opts_into_marker_mode() {
        let scratch = TempDir::new().unwrap();
        let config_path = scratch.path().join("config.json");
        let mut config = config_at(&scratch.path().join("root"), &config_path);
        config.inner.last_update = Some(LEGACY_STAMP.to_owned());
        let marker = scratch.path().join("scoop_lastupdate");

        config.set("last_update", "").unwrap();
        assert!(config.inner.last_update.is_none());

        config.set_lastupdate_in(&marker, STAMP).unwrap();

        assert_eq!(std::fs::read_to_string(&marker).unwrap(), STAMP);
        let written: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert!(written.get("last_update").is_none());
    }
}
