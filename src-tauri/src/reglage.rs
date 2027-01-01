use serde::{Deserialize, Serialize};

pub const NOMBRE_DE_BANDES: usize = 10;
pub const FREQUENCES_EN_HERTZ: [f64; NOMBRE_DE_BANDES] =
    [32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];
pub const PUISSANCE_MINIMALE: f64 = -12.0;
pub const PUISSANCE_MAXIMALE: f64 = 9.0;
pub const BANDE_MINIMALE: f64 = -12.0;
pub const BANDE_MAXIMALE: f64 = 12.0;

/// Ce que l'utilisateur règle, en décibels.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reglage {
    pub puissance: f64,
    pub bandes: [f64; NOMBRE_DE_BANDES],
}

impl Default for Reglage {
    /// Propose un réglage trouvé à l'oreille sur une Sound Blaster GS3.
    fn default() -> Self {
        Reglage {
            puissance: 2.9,
            bandes: [4.0, 0.0, -1.2, -1.6, 6.1, -1.2, 0.4, 1.6, 0.0, 8.9],
        }
    }
}

impl Reglage {
    /// Ramène chaque valeur dans les limites qui protègent la barre.
    pub fn borner(&self) -> Reglage {
        Reglage {
            puissance: self.puissance.clamp(PUISSANCE_MINIMALE, PUISSANCE_MAXIMALE),
            bandes: self.bandes.map(|gain| gain.clamp(BANDE_MINIMALE, BANDE_MAXIMALE)),
        }
    }
}
