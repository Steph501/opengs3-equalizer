use crate::reglage::{Reglage, FREQUENCES_EN_HERTZ};

/// Puissance ajoutée à la GS3 quand l'utilisateur laisse la sienne à zéro, en décibels.
const PUISSANCE_DE_BASE: f64 = 7.6;
const LARGEUR_D_UNE_BANDE: f64 = 1.25;
/// Correction propre à la GS3 : genre, fréquence, largeur, gain.
const CORRECTION_DE_LA_GS3: [(&str, f64, f64, f64); 5] = [
    ("bq_highpass", 50.0, 0.7, 0.0),
    ("bq_lowshelf", 180.0, 0.7, 5.0),
    ("bq_peaking", 800.0, 1.0, -3.0),
    ("bq_peaking", 3000.0, 1.0, -4.0),
    ("bq_highshelf", 8000.0, 0.7, -2.0),
];
/// Suffixes des noms de filtre : gauche et droite.
const CANAUX: [&str; 2] = ["g", "d"];
/// PipeWire refuse sans le dire un traitement plus long ; les noms de filtre restent donc courts.
const LONGUEUR_ACCEPTEE_PAR_PIPEWIRE: usize = 4000;

/// Un filtre tel que PipeWire le décrit.
struct Filtre {
    nom: String,
    genre: &'static str,
    frequence: f64,
    largeur: f64,
    gain: f64,
}

/// Décrit pour PipeWire tout le traitement du son correspondant à un réglage.
pub fn decrire_traitement(reglage: &Reglage) -> Result<String, String> {
    let filtres = lister_filtres(reglage);
    let amplification = convertir_decibels_en_facteur(PUISSANCE_DE_BASE + reglage.puissance);
    let mut noeuds = Vec::new();
    let mut liens = Vec::new();
    for canal in CANAUX {
        noeuds.push(format!("{{type=builtin name=puissance{canal} label=linear control={{Mult={amplification:.4}}}}}"));
        let mut precedent = format!("puissance{canal}");
        for filtre in &filtres {
            let nom_sur_ce_canal = format!("{}{canal}", filtre.nom);
            noeuds.push(decrire_filtre(filtre, &nom_sur_ce_canal));
            liens.push(format!("{{output=\"{precedent}:Out\" input=\"{nom_sur_ce_canal}:In\"}}"));
            precedent = nom_sur_ce_canal;
        }
    }
    let dernier_filtre = &filtres[filtres.len() - 1].nom;
    let traitement = format!(
        "{{nodes=[{}] links=[{}] inputs=[\"puissanceg:In\" \"puissanced:In\"] outputs=[\"{dernier_filtre}g:Out\" \"{dernier_filtre}d:Out\"]}}",
        noeuds.join(" "),
        liens.join(" ")
    );
    if traitement.len() > LONGUEUR_ACCEPTEE_PAR_PIPEWIRE {
        return Err("These settings are too long for PipeWire.".into());
    }
    Ok(traitement)
}

/// Réunit la correction de la barre et les dix bandes de l'utilisateur.
fn lister_filtres(reglage: &Reglage) -> Vec<Filtre> {
    let correction = CORRECTION_DE_LA_GS3.iter().enumerate().map(|(rang, &(genre, frequence, largeur, gain))| Filtre {
        nom: format!("c{rang}"),
        genre,
        frequence,
        largeur,
        gain,
    });
    let bandes = FREQUENCES_EN_HERTZ.iter().zip(reglage.bandes).enumerate().map(|(rang, (&frequence, gain))| Filtre {
        nom: format!("b{rang}"),
        genre: "bq_peaking",
        frequence,
        largeur: LARGEUR_D_UNE_BANDE,
        gain,
    });
    correction.chain(bandes).collect()
}

/// Décrit un filtre sur un canal.
fn decrire_filtre(filtre: &Filtre, nom: &str) -> String {
    format!(
        "{{type=builtin name={nom} label={} control={{Freq={:.1} Q={:.2} Gain={:.2}}}}}",
        filtre.genre, filtre.frequence, filtre.largeur, filtre.gain
    )
}

/// Convertit des décibels en facteur d'amplification.
fn convertir_decibels_en_facteur(decibels: f64) -> f64 {
    10f64.powf(decibels / 20.0)
}
