use crate::{
    memoire,
    reglage::{Reglage, NOMBRE_DE_BANDES},
};
use serde::Serialize;
use std::{collections::BTreeMap, path::Path};

const LONGUEUR_MAXIMALE_D_UN_NOM: usize = 40;

/// Un timbre fourni avec l'application ; il laisse la puissance où elle est.
#[derive(Serialize)]
pub struct ProfilFourni {
    nom: &'static str,
    bandes: [f64; NOMBRE_DE_BANDES],
}

/// Les réglages que l'utilisateur a nommés, puissance comprise.
pub type ProfilsPersonnels = BTreeMap<String, Reglage>;

/// Les timbres fournis. Hormis les deux premiers, ils viennent des courbes à huit bandes
/// des casques Soundcore, relevées dans OpenSCQ30 et recalculées pour dix bandes.
pub const PROFILS_FOURNIS: [ProfilFourni; 21] = [
    fournir("Neutral", [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    fournir("GS3", [4.0, 0.0, -1.2, -1.6, 6.1, -1.2, 0.4, 1.6, 0.0, 8.9]),
    fournir("Acoustic", [-0.3, 1.4, 3.3, 1.0, 2.0, 2.5, 4.1, 4.0, 3.4, 1.3]),
    fournir("Bass booster", [-0.3, 1.3, 4.1, 2.3, 0.6, -0.1, 0.0, 0.0, 0.0, 0.0]),
    fournir("Bass reducer", [0.3, -1.3, -4.1, -2.3, -0.6, 0.1, 0.0, 0.0, 0.0, 0.0]),
    fournir("Classical", [-0.2, 0.8, 3.5, 1.5, -2.5, -1.4, 0.7, 2.3, 3.5, 2.8]),
    fournir("Dance", [-0.2, 1.0, 0.6, -3.0, -0.2, 1.4, 2.0, 1.9, -0.5, -2.3]),
    fournir("Deep", [-0.2, 0.7, 1.7, 1.4, 3.2, 2.8, 0.8, -2.8, -4.6, -3.5]),
    fournir("Electronic", [-0.2, 0.9, 3.2, 0.4, -1.1, 2.1, 1.0, 2.4, 3.1, 2.0]),
    fournir("Hip-hop", [-0.1, 0.5, 2.7, 1.9, -1.6, 0.2, 1.2, -0.5, 2.7, 2.1]),
    fournir("Jazz", [-0.1, 0.6, 2.4, 0.8, -2.4, -1.4, 0.7, 2.3, 3.5, 2.8]),
    fournir("Latin", [0.0, 0.0, 0.1, -0.6, -2.1, -2.0, -1.5, 0.9, 4.0, 3.5]),
    fournir("Lounge", [0.1, -0.5, -0.3, 2.9, 3.9, 2.2, -1.1, -0.9, 2.0, 0.6]),
    fournir("Piano", [0.1, -0.2, 0.9, 3.3, 2.5, 2.4, 4.6, 4.3, 3.3, 2.8]),
    fournir("Podcast", [0.3, -1.2, -1.8, 3.1, 4.1, 3.7, 2.7, 1.5, -0.8, -1.5]),
    fournir("Pop", [0.1, -0.4, -0.6, 1.7, 3.2, 2.5, 0.3, -1.3, -2.5, -2.1]),
    fournir("RnB", [-0.5, 2.0, 5.4, 0.4, -2.5, -0.8, 2.6, 2.9, 3.5, 2.8]),
    fournir("Rock", [-0.2, 0.9, 3.1, 1.0, -1.3, -0.5, 1.7, 3.3, 4.6, 3.5]),
    fournir("Spoken word", [0.2, -0.9, -3.1, -1.0, 1.5, 2.1, 1.7, 0.8, -1.1, -2.2]),
    fournir("Treble booster", [0.1, -0.6, -2.1, -2.0, -1.8, -0.4, 1.5, 1.9, 2.8, 2.9]),
    fournir("Treble reducer", [0.0, 0.0, 0.0, 0.1, -0.5, -2.4, -3.4, -3.9, -4.9, -4.2]),
];

/// Décrit un timbre fourni.
const fn fournir(nom: &'static str, bandes: [f64; NOMBRE_DE_BANDES]) -> ProfilFourni {
    ProfilFourni { nom, bandes }
}

/// Garde un réglage sous un nom ; un profil personnel du même nom est remplacé.
pub fn garder_profil(configuration: &Path, nom: &str, reglage: &Reglage) -> Result<ProfilsPersonnels, String> {
    let nom = verifier_nom(nom)?;
    let mut profils = memoire::lire_profils(configuration)?;
    profils.insert(nom, reglage.borner());
    memoire::ecrire_profils(configuration, &profils)?;
    Ok(profils)
}

/// Supprime un profil personnel.
pub fn supprimer_profil(configuration: &Path, nom: &str) -> Result<ProfilsPersonnels, String> {
    let mut profils = memoire::lire_profils(configuration)?;
    profils.remove(nom).ok_or("This profile no longer exists.")?;
    memoire::ecrire_profils(configuration, &profils)?;
    Ok(profils)
}

/// Refuse un nom vide, trop long ou déjà pris par un timbre fourni.
fn verifier_nom(nom: &str) -> Result<String, String> {
    let nom = nom.trim();
    if nom.is_empty() {
        return Err("Give the profile a name.".into());
    }
    if nom.chars().count() > LONGUEUR_MAXIMALE_D_UN_NOM {
        return Err(format!("A profile name has {LONGUEUR_MAXIMALE_D_UN_NOM} characters at most."));
    }
    if PROFILS_FOURNIS.iter().any(|fourni| fourni.nom.eq_ignore_ascii_case(nom)) {
        return Err(format!("“{nom}” is a built-in profile. Choose another name."));
    }
    Ok(nom.to_string())
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::filtre::decrire_traitement;
    use std::{env, fs, process};

    #[test]
    fn un_profil_se_garde_se_relit_et_se_supprime() {
        let dossier = env::temp_dir().join(format!("opengs3-essai-{}", process::id()));
        let reglage = Reglage { puissance: 14.3, bandes: [1.5; NOMBRE_DE_BANDES] };
        garder_profil(&dossier, "  Salon ", &reglage).unwrap();
        assert_eq!(memoire::lire_profils(&dossier).unwrap().get("Salon"), Some(&reglage));
        assert!(supprimer_profil(&dossier, "Salon").unwrap().is_empty());
        assert!(supprimer_profil(&dossier, "Salon").is_err());
        fs::remove_dir_all(&dossier).unwrap();
    }

    #[test]
    fn un_nom_vide_trop_long_ou_deja_fourni_est_refuse() {
        for nom in ["  ", "rnb", &"a".repeat(LONGUEUR_MAXIMALE_D_UN_NOM + 1)] {
            assert!(verifier_nom(nom).is_err(), "{nom}");
        }
    }

    #[test]
    fn chaque_profil_fourni_est_accepte_a_toute_puissance() {
        for profil in &PROFILS_FOURNIS {
            for puissance in [-36.0, 20.0] {
                assert!(decrire_traitement(&Reglage { puissance, bandes: profil.bandes }).is_ok(), "{}", profil.nom);
            }
        }
    }
}
