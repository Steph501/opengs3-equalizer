use crate::memoire::ecrire_fichier;
use serde_json::{json, Value};
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    thread::sleep,
    time::Duration,
};

const NOM_DE_LA_SORTIE: &str = "alsa_output.usb-Creative_Technology_Ltd_Sound_Blaster_GS3";
const NOM_DE_LA_CARTE: &str = "alsa_card.usb-Creative_Technology_Ltd_Sound_Blaster_GS3";
const IDENTIFIANT_USB: &str = "041e:3298";
const FICHIER_PERMANENT: &str = "wireplumber/wireplumber.conf.d/51-barre-gs3.conf";
const SECONDES_D_ATTENTE_DE_LA_BARRE: u32 = 12;
const SECONDES_ACCORDEES_A_UNE_COMMANDE: &str = "10";

/// La barre telle que PipeWire la voit.
pub struct Barre {
    numero_de_sortie: u64,
    volume_dose_par_l_ordinateur: bool,
}

/// Cherche la barre parmi les sorties son, si elle est allumée.
pub fn chercher_barre() -> Result<Option<Barre>, String> {
    let description = lancer("pw-dump", &[])?;
    let objets: Vec<Value> = serde_json::from_str(&description).map_err(|erreur| format!("Réponse de PipeWire illisible : {erreur}"))?;
    let sortie = objets.iter().find(|objet| propriete_commence_par(objet, "node.name", NOM_DE_LA_SORTIE));
    let carte = objets
        .iter()
        .find(|objet| objet["type"] == "PipeWire:Interface:Device" && propriete_commence_par(objet, "device.name", NOM_DE_LA_CARTE));
    let volume_dose_par_l_ordinateur = carte.is_some_and(|carte| est_vrai(&carte["info"]["props"]["api.alsa.soft-mixer"]));
    let numero_de_sortie = sortie.and_then(|sortie| sortie["id"].as_u64());
    Ok(numero_de_sortie.map(|numero_de_sortie| Barre { numero_de_sortie, volume_dose_par_l_ordinateur }))
}

/// Fait entendre un traitement tout de suite, sans l'enregistrer.
pub fn faire_entendre(barre: &Barre, traitement: &str) -> Result<(), String> {
    let parametres = json!({ "params": ["audioconvert.filter-graph", traitement] }).to_string();
    lancer("pw-cli", &["set-param", &barre.numero_de_sortie.to_string(), "Props", &parametres])?;
    Ok(())
}

/// Rend un traitement permanent pour la barre.
pub fn rendre_permanent(dossier_de_configuration: &Path, barre: &Barre, traitement: &str) -> Result<(), String> {
    ecrire_fichier(&dossier_de_configuration.join(FICHIER_PERMANENT), &decrire_regle_permanente(traitement))?;
    if barre.volume_dose_par_l_ordinateur {
        faire_entendre(barre, traitement)?;
    } else {
        lancer("systemctl", &["--user", "restart", "wireplumber"])?;
        attendre_volume_dose_par_l_ordinateur()?;
    }
    mettre_la_barre_a_plein_rendement()
}

/// Remet le volume interne de la barre au maximum, si l'ordinateur dose le son.
pub fn retablir_plein_rendement(barre: &Barre) -> Result<(), String> {
    if barre.volume_dose_par_l_ordinateur {
        mettre_la_barre_a_plein_rendement()?;
    }
    Ok(())
}

/// Attend que la barre revienne avec son volume dosé par l'ordinateur.
fn attendre_volume_dose_par_l_ordinateur() -> Result<(), String> {
    for _ in 0..SECONDES_D_ATTENTE_DE_LA_BARRE {
        sleep(Duration::from_secs(1));
        if chercher_barre()?.is_some_and(|barre| barre.volume_dose_par_l_ordinateur) {
            return Ok(());
        }
    }
    Err("La barre n'est pas revenue après l'enregistrement.".into())
}

/// Met le volume interne de la barre au maximum.
fn mettre_la_barre_a_plein_rendement() -> Result<(), String> {
    let carte = chercher_numero_de_carte().ok_or("La carte son de la barre est introuvable.")?;
    lancer("amixer", &["-q", "-c", &carte, "sset", "PCM", "100%"])?;
    Ok(())
}

/// Cherche le numéro de carte son de la barre d'après son identifiant USB.
fn chercher_numero_de_carte() -> Option<String> {
    let cartes = fs::read_dir("/proc/asound").ok()?;
    cartes.flatten().find_map(|carte| {
        let identifiant = fs::read_to_string(carte.path().join("usbid")).ok()?;
        let numero = carte.file_name().to_str()?.strip_prefix("card")?.to_string();
        (identifiant.trim() == IDENTIFIANT_USB).then_some(numero)
    })
}

/// Rédige la règle que le gestionnaire de son relit à chaque démarrage.
fn decrire_regle_permanente(traitement: &str) -> String {
    let traitement_entre_guillemets = json!(traitement);
    format!(
        r#"# Écrit par « Réglage de la barre ». Le supprimer annule le réglage au prochain démarrage.
monitor.alsa.rules = [
  {{ matches = [ {{ device.name = "~{NOM_DE_LA_CARTE}.*" }} ]
    actions = {{ update-props = {{ api.alsa.soft-mixer = true }} }} }}
  {{ matches = [ {{ node.name = "~{NOM_DE_LA_SORTIE}.*" }} ]
    actions = {{ update-props = {{ audioconvert.filter-graph = {traitement_entre_guillemets} }} }} }}
]
"#
    )
}

/// Dit si une propriété d'un objet PipeWire commence par un texte.
fn propriete_commence_par(objet: &Value, propriete: &str, debut: &str) -> bool {
    objet["info"]["props"][propriete].as_str().is_some_and(|valeur| valeur.starts_with(debut))
}

/// Dit si une propriété PipeWire vaut vrai, écrite en booléen ou en texte.
fn est_vrai(valeur: &Value) -> bool {
    valeur == &json!(true) || valeur == &json!("true")
}

/// Lance une commande du système et rend ce qu'elle affiche.
fn lancer(commande: &str, arguments: &[&str]) -> Result<String, String> {
    let resultat = Command::new("timeout")
        .arg(SECONDES_ACCORDEES_A_UNE_COMMANDE)
        .arg(commande)
        .args(arguments)
        .stdin(Stdio::null())
        .output()
        .map_err(|erreur| format!("{commande} ne se lance pas : {erreur}"))?;
    if !resultat.status.success() {
        return Err(format!("{commande} a échoué : {}", String::from_utf8_lossy(&resultat.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&resultat.stdout).into_owned())
}
