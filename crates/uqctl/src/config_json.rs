//! `uqctl clip config` and `uqctl pad config` as JSON, for the Settings pages.

use serde::Serialize;

/// `cfg` as JSON, with what a new user has under `defaults`, so a page can tell which settings
/// were changed.
pub fn with_defaults<T: Serialize + Default>(cfg: &T) -> Result<String, String> {
    let mut v = serde_json::to_value(cfg).map_err(|e| e.to_string())?;
    v["defaults"] = serde_json::to_value(T::default()).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&v).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_config_comes_with_its_defaults() {
        let cfg = uqlip::config::Config {
            max_items: 50,
            ..Default::default()
        };
        let v: serde_json::Value =
            serde_json::from_str(&super::with_defaults(&cfg).unwrap()).unwrap();
        assert_eq!(v["max_items"], 50);
        assert_eq!(v["defaults"]["max_items"], 200);
        assert_eq!(v["defaults"]["privacy"]["skip_secret_looking"], true);
    }
}
