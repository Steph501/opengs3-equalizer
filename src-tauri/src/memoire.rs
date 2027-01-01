use crate::{profils::ProfilsPersonnels, reglage::Reglage};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

const DOSSIER_DE_L_APPLICATION: &str = "opengs3-equalizer";
const REGLAGE_COURANT: &str = "reglage.json";
const REGLAGE_PRECEDENT: &str = "precedent.json";
const PROFILS: &str = "profils.json";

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
        ecrire_json(&situer(dossier_de_configuration, REGLAGE_PRECEDENT), &ancien)?;
    }
    ecrire_json(&situer(dossier_de_configuration, REGLAGE_COURANT), nouveau)
}

/// Lit les profils de l'utilisateur ; aucun tant qu'il n'en a pas gardé.
pub fn lire_profils(dossier_de_configuration: &Path) -> Result<ProfilsPersonnels, String> {
    let mut profils: ProfilsPersonnels = lire_json(&situer(dossier_de_configuration, PROFILS))?.unwrap_or_default();
    profils.values_mut().for_each(|reglage| *reglage = reglage.borner());
    Ok(profils)
}

/// Écrit les profils de l'utilisateur.
pub fn ecrire_profils(dossier_de_configuration: &Path, profils: &ProfilsPersonnels) -> Result<(), String> {
    ecrire_json(&situer(dossier_de_configuration, PROFILS), profils)
}

/// Écrit un fichier en entier ou pas du tout.
pub fn ecrire_fichier(chemin: &Path, contenu: &str) -> Result<(), String> {
    let brouillon = chemin.with_extension("brouillon");
    let dossier = chemin.parent().ok_or("Configuration folder not found.")?;
    fs::create_dir_all(dossier)
        .and_then(|_| fs::write(&brouillon, contenu))
        .and_then(|_| fs::rename(&brouillon, chemin))
        .map_err(|erreur| format!("Cannot write to {}: {erreur}", chemin.display()))
}

/// Situe un fichier de l'application dans le dossier de configuration.
fn situer(dossier_de_configuration: &Path, fichier: &str) -> PathBuf {
    dossier_de_configuration.join(DOSSIER_DE_L_APPLICATION).join(fichier)
}

/// Lit un fichier de réglage, s'il existe.
fn lire_reglage(chemin: &Path) -> Result<Option<Reglage>, String> {
    Ok(lire_json::<Reglage>(chemin)?.map(|reglage| reglage.borner()))
}

/// Lit un fichier de l'application, s'il existe.
fn lire_json<T: DeserializeOwned>(chemin: &Path) -> Result<Option<T>, String> {
    if !chemin.exists() {
        return Ok(None);
    }
    let contenu = fs::read_to_string(chemin).map_err(|erreur| format!("Cannot read {}: {erreur}", chemin.display()))?;
    serde_json::from_str(&contenu).map(Some).map_err(|erreur| format!("Unreadable settings in {}: {erreur}", chemin.display()))
}

/// Écrit un fichier de l'application.
fn ecrire_json(chemin: &Path, valeur: &impl Serialize) -> Result<(), String> {
    let contenu = serde_json::to_string_pretty(valeur).map_err(|erreur| erreur.to_string())?;
    ecrire_fichier(chemin, &contenu)
}
