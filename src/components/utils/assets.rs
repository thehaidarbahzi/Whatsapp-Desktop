use include_assets::{NamedArchive, include_dir};
use std::sync::OnceLock;

static ASSETS: OnceLock<NamedArchive> = OnceLock::new();

pub fn load_asset() -> &'static NamedArchive {
    ASSETS.get_or_init(|| NamedArchive::load(include_dir!("src/assets")))
}
