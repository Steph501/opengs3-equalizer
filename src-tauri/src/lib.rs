mod filtre;
mod memoire;
mod reglage;
#[cfg(target_os = "linux")]
#[path = "sortie_linux.rs"]
mod sortie;

use reglage::Reglage;
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
};
use tauri::{AppHandle, Manager, State, Window, WindowEvent};

const BARRE_ABSENTE: &str = "La barre n'est pas détectée. Est-elle allumée et branchée en USB ?";

/// Retient si le son entendu diffère du réglage enregistré.
#[derive(Default)]
struct EssaiEnCours(AtomicBool);

/// Ce que la fenêtre affiche à l'ouverture et après chaque enregistrement.
#[derive(Serialize)]
struct Etat {
    barre_presente: bool,
    reglage: Reglage,
    retour_possible: bool,
    frequences: [f64; reglage::NOMBRE_DE_BANDES],
    limites_puissance: [f64; 2],
    limites_bande: [f64; 2],
}

/// Donne l'état de la barre et le réglage enregistré.
#[tauri::command(async)]
fn lire_etat(application: AppHandle) -> Result<Etat, String> {
    let barre = sortie::chercher_barre()?;
    if let Some(barre) = &barre {
        sortie::retablir_plein_rendement(barre)?;
    }
    decrire_etat(&situer_configuration(&application)?, barre.is_some())
}

/// Fait entendre un réglage sans l'enregistrer.
#[tauri::command(async)]
fn essayer(reglage: Reglage, essai: State<EssaiEnCours>) -> Result<(), String> {
    let barre = sortie::chercher_barre()?.ok_or(BARRE_ABSENTE)?;
    essai.0.store(true, Ordering::SeqCst);
    sortie::faire_entendre(&barre, &filtre::decrire_traitement(&reglage.borner())?)
}

/// Enregistre un réglage et le rend permanent.
#[tauri::command(async)]
fn enregistrer(application: AppHandle, reglage: Reglage, essai: State<EssaiEnCours>) -> Result<Etat, String> {
    let configuration = situer_configuration(&application)?;
    let barre = sortie::chercher_barre()?.ok_or(BARRE_ABSENTE)?;
    let reglage = reglage.borner();
    sortie::rendre_permanent(&configuration, &barre, &filtre::decrire_traitement(&reglage)?)?;
    memoire::remplacer_reglage(&configuration, &reglage)?;
    essai.0.store(false, Ordering::SeqCst);
    decrire_etat(&configuration, true)
}

/// Annule l'essai et remet le réglage enregistré.
#[tauri::command(async)]
fn annuler_essai(application: AppHandle, essai: State<EssaiEnCours>) -> Result<Etat, String> {
    let configuration = situer_configuration(&application)?;
    let barre = sortie::chercher_barre()?.ok_or(BARRE_ABSENTE)?;
    faire_entendre_reglage_enregistre(&configuration, &barre)?;
    essai.0.store(false, Ordering::SeqCst);
    decrire_etat(&configuration, true)
}

/// Remet en service le réglage d'avant le dernier enregistrement.
#[tauri::command(async)]
fn revenir_au_precedent(application: AppHandle, essai: State<EssaiEnCours>) -> Result<Etat, String> {
    let configuration = situer_configuration(&application)?;
    let precedent = memoire::lire_reglage_precedent(&configuration)?.ok_or("Il n'y a pas de réglage précédent.")?;
    enregistrer(application, precedent, essai)
}

/// Réunit ce que la fenêtre doit afficher.
fn decrire_etat(configuration: &Path, barre_presente: bool) -> Result<Etat, String> {
    Ok(Etat {
        barre_presente,
        reglage: memoire::lire_reglage_courant(configuration)?,
        retour_possible: memoire::lire_reglage_precedent(configuration)?.is_some(),
        frequences: reglage::FREQUENCES_EN_HERTZ,
        limites_puissance: [reglage::PUISSANCE_MINIMALE, reglage::PUISSANCE_MAXIMALE],
        limites_bande: [reglage::BANDE_MINIMALE, reglage::BANDE_MAXIMALE],
    })
}

/// Situe le dossier de configuration de l'utilisateur.
fn situer_configuration(application: &AppHandle) -> Result<PathBuf, String> {
    application.path().config_dir().map_err(|erreur| erreur.to_string())
}

/// Remet le son enregistré quand la fenêtre se ferme sur un essai.
fn abandonner_essai(fenetre: &Window) -> Result<(), String> {
    let essai_abandonne = fenetre.state::<EssaiEnCours>().0.swap(false, Ordering::SeqCst);
    if !essai_abandonne {
        return Ok(());
    }
    match sortie::chercher_barre()? {
        Some(barre) => faire_entendre_reglage_enregistre(&situer_configuration(fenetre.app_handle())?, &barre),
        None => Ok(()),
    }
}

/// Fait entendre le réglage enregistré.
fn faire_entendre_reglage_enregistre(configuration: &Path, barre: &sortie::Barre) -> Result<(), String> {
    let enregistre = memoire::lire_reglage_courant(configuration)?;
    sortie::faire_entendre(barre, &filtre::decrire_traitement(&enregistre)?)
}

/// Ouvre la fenêtre de réglage.
pub fn ouvrir_application() {
    tauri::Builder::default()
        .manage(EssaiEnCours::default())
        .invoke_handler(tauri::generate_handler![lire_etat, essayer, enregistrer, annuler_essai, revenir_au_precedent])
        .on_window_event(|fenetre, evenement| {
            if let WindowEvent::CloseRequested { .. } = evenement {
                if let Err(erreur) = abandonner_essai(fenetre) {
                    eprintln!("{erreur}");
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("La fenêtre de réglage ne s'ouvre pas");
}
