//! Tous les fichiers du jeu sont intégrés à l'exécutable : rien à installer à côté.

use bevy::asset::io::embedded::EmbeddedAssetRegistry;
use bevy::prelude::*;
use std::path::{Path, PathBuf};

macro_rules! files {
    ($($name:literal),* $(,)?) => {
        &[$(($name, include_bytes!(concat!("../assets/", $name)) as &'static [u8])),*]
    };
}

const FILES: &[(&str, &[u8])] = files!(
    "web/map_cratere.glb",
    "web/map_glacier.glb",
    "web/map_station.glb",
    "web/map_desert.glb",
    "web/map_jungle.glb",
    "web/map_neon.glb",
    "web/char_pyro.glb",
    "web/char_givre.glb",
    "web/char_ninja.glb",
    "web/char_tempete.glb",
    "web/char_golem.glb",
    "web/char_spectre.glb",
    "web/char_vampire.glb",
    "web/vm_pistol.glb",
    "web/vm_shotgun.glb",
    "web/vm_sniper.glb",
    "web/vm_grenade.glb",
    "web/vm_smg.glb",
    "web/vm_crossbow.glb",
    "web/vm_flamer.glb",
    "web/wm_smg.glb",
    "web/wm_crossbow.glb",
    "web/wm_flamer.glb",
    "tex/glowTex.png",
    "tex/flashTex.png",
    "ChakraPetch-Bold.ttf",
    "Barlow-Medium.ttf",
    "Barlow-SemiBold.ttf",
    "logo/logo256.png",
    "icons/dash.png",
    "icons/shield.png",
    "icons/melee.png",
    "icons/abil_pyro.png",
    "icons/abil_givre.png",
    "icons/abil_ninja.png",
    "icons/ult_pyro.png",
    "icons/ult_givre.png",
    "icons/ult_ninja.png",
    "portraits/pyro.png",
    "portraits/givre.png",
    "portraits/ninja.png",
    "portraits/tempete.png",
    "portraits/golem.png",
    "portraits/spectre.png",
    "portraits/vampire.png",
    "icons/abil_tempete.png",
    "icons/abil_golem.png",
    "icons/abil_spectre.png",
    "icons/abil_vampire.png",
    "icons/ult_tempete.png",
    "icons/ult_golem.png",
    "icons/ult_spectre.png",
    "icons/ult_vampire.png",
);

pub struct EmbeddedFilesPlugin;

impl Plugin for EmbeddedFilesPlugin {
    fn build(&self, app: &mut App) {
        let reg = app.world_mut().resource_mut::<EmbeddedAssetRegistry>();
        for (name, bytes) in FILES {
            reg.insert_asset(PathBuf::from(name), Path::new(&format!("brasier/{name}")), *bytes);
        }
    }
}

/// Chemin d'un fichier intégré, à donner à `AssetServer::load`.
pub fn path(name: &str) -> String {
    format!("embedded://brasier/{name}")
}

#[derive(Resource, Clone)]
pub struct Fonts {
    pub display: Handle<Font>,
    pub body: Handle<Font>,
    pub body_bold: Handle<Font>,
}

pub fn load_fonts(mut commands: Commands, server: Res<AssetServer>) {
    commands.insert_resource(Fonts {
        display: server.load(path("ChakraPetch-Bold.ttf")),
        body: server.load(path("Barlow-Medium.ttf")),
        body_bold: server.load(path("Barlow-SemiBold.ttf")),
    });
}
