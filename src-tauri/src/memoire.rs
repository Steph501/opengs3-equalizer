use crate::reglage::Reglage;
use std::{
    fs,
    path::{Path, PathBuf},
};

const DOSSIER_DE_L_APPLICATION: &str = "opengs3-equalizer";
const REGLAGE_COURANT: &str = "reglage.json";
const REGLAGE_PRECEDENT: &str = "precedent.json";

/// Lit le réglage enregistré, ou celui proposé au départ.
pub fn lire_reglage_courant(dossier_de_configuration: &Path) -> Result<Reglage, String> {
    let enregistre = lire_reglage(&situer(dossier_de_configuration, REGLAGE_COURANT))?;
    Ok(enregistre.unwrap_or_default())
}

/// Lit le réglage d'avant le dernier enregistrement, s'il existe.
pub fn lire_reglage_precedent(dossier_de_configuration: &Path) -> Result<Option<Reglage>, String> {
    lire_reglage(&situer(dossier_de_configuration, REGLAGE_PRECEDENT))
}

/// Enregistre un réglage et garde l'ancien pour pouvoir y revenir.
pub fn remplacer_reglage(dossier_de_configuration: &Path, nouveau: &Reglage) -> Result<(), String> {
    let ancien = lire_reglage_courant(dossier_de_configuration)?;
    if ancien != *nouveau {
        ecrire_reglage(&situer(dossier_de_configuration, REGLAGE_PRECEDENT), &ancien)?;
    }
    ecrire_reglage(&situer(dossier_de_configuration, REGLAGE_COURANT), nouveau)
}

/// Écrit un fichier en entier ou pas du tout.
pub fn ecrire_fichier(chemin: &Path, contenu: &str) -> Result<(), String> {
    let brouillon = chemin.with_extension("brouillon");
    let dossier = chemin.parent().ok_or("Dossier de configuration introuvable.")?;
    fs::create_dir_all(dossier)
        .and_then(|_| fs::write(&brouillon, contenu))
        .and_then(|_| fs::rename(&brouillon, chemin))
        .map_err(|erreur| format!("Écriture impossible dans {} : {erreur}", chemin.display()))
}

/// Situe un fichier de l'application dans le dossier de configuration.
fn situer(dossier_de_configuration: &Path, fichier: &str) -> PathBuf {
    dossier_de_configuration.join(DOSSIER_DE_L_APPLICATION).join(fichier)
}

/// Lit un fichier de réglage, s'il existe.
fn lire_reglage(chemin: &Path) -> Result<Option<Reglage>, String> {
    if !chemin.exists() {
        return Ok(None);
    }
    let contenu = fs::read_to_string(chemin).map_err(|erreur| format!("Lecture impossible de {} : {erreur}", chemin.display()))?;
    let reglage: Reglage =
        serde_json::from_str(&contenu).map_err(|erreur| format!("Réglage illisible dans {} : {erreur}", chemin.display()))?;
    Ok(Some(reglage.borner()))
}

/// Écrit un réglage dans un fichier.
fn ecrire_reglage(chemin: &Path, reglage: &Reglage) -> Result<(), String> {
    let contenu = serde_json::to_string_pretty(reglage).map_err(|erreur| erreur.to_string())?;
    ecrire_fichier(chemin, &contenu)
}
