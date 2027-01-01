const { invoke } = window.__TAURI__.core;
const { getVersion } = window.__TAURI__.app;
const DELAI_AVANT_ESSAI = 120;
const curseurPuissance = document.getElementById('puissance');
const valeurPuissance = document.getElementById('valeur-puissance');
const zoneBandes = document.getElementById('bandes');
const boutonEnregistrer = document.getElementById('enregistrer');
const boutonRevenir = document.getElementById('revenir');
const message = document.getElementById('message');
const fenetreAPropos = document.getElementById('a-propos');
let minuterieEssai = null;
let reglageModifie = false;
let travailEnCours = Promise.resolve();

/** Écrit un gain avec son signe et une virgule. */
function ecrireGain(gain) {
  const signe = gain > 0 ? '+' : gain < 0 ? '−' : '';
  return signe + Math.abs(gain).toFixed(1).replace('.', ',');
}

/** Écrit une fréquence en hertz ou en kilohertz. */
function ecrireFrequence(frequence) {
  return frequence < 1000 ? `${frequence} Hz` : `${frequence / 1000} kHz`;
}

/** Place un curseur sur une valeur, dans ses limites. */
function placerCurseur(curseur, limites, gain) {
  [curseur.min, curseur.max] = limites;
  curseur.value = gain;
}

/** Crée la colonne d'une fréquence. */
function creerBande(frequence) {
  const colonne = document.getElementById('modele-bande').content.cloneNode(true);
  colonne.querySelector('.frequence').textContent = ecrireFrequence(frequence);
  zoneBandes.append(colonne);
}

/** Liste les curseurs des dix colonnes. */
function listerCurseursDeBande() {
  return [...zoneBandes.querySelectorAll('input')];
}

/** Lit le réglage affiché par les curseurs. */
function lireReglageAffiche() {
  return { puissance: Number(curseurPuissance.value), bandes: listerCurseursDeBande().map((curseur) => Number(curseur.value)) };
}

/** Écrit en chiffres la valeur de chaque curseur. */
function ecrireValeurs() {
  valeurPuissance.textContent = `${ecrireGain(Number(curseurPuissance.value))} dB`;
  for (const curseur of listerCurseursDeBande()) {
    curseur.previousElementSibling.textContent = ecrireGain(Number(curseur.value));
  }
}

/** Affiche l'état renvoyé par l'application. */
function afficherEtat(etat) {
  if (!zoneBandes.children.length) {
    etat.frequences.forEach(creerBande);
  }
  placerCurseur(curseurPuissance, etat.limites_puissance, etat.reglage.puissance);
  listerCurseursDeBande().forEach((curseur, rang) => placerCurseur(curseur, etat.limites_bande, etat.reglage.bandes[rang]));
  ecrireValeurs();
  reglageModifie = false;
  boutonEnregistrer.disabled = !etat.barre_presente;
  boutonRevenir.disabled = !etat.barre_presente || !etat.retour_possible;
}

/** Fait passer les demandes à l'application l'une après l'autre. */
function demander(commande, parametres) {
  travailEnCours = travailEnCours.catch(() => {}).then(() => invoke(commande, parametres));
  return travailEnCours;
}

/** Fait entendre le réglage affiché. */
async function essayerReglageAffiche() {
  try {
    await demander('essayer', { reglage: lireReglageAffiche() });
    message.textContent = 'Essai en cours, pas encore enregistré.';
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Attend une pause du curseur avant de faire entendre le réglage. */
function prevoirEssai() {
  ecrireValeurs();
  reglageModifie = true;
  boutonRevenir.disabled = boutonEnregistrer.disabled;
  clearTimeout(minuterieEssai);
  minuterieEssai = setTimeout(essayerReglageAffiche, DELAI_AVANT_ESSAI);
}

/** Lance une commande et affiche le réglage qui en résulte. */
async function afficherResultat(commande, parametres, confirmation) {
  clearTimeout(minuterieEssai);
  try {
    afficherEtat(await demander(commande, parametres));
    message.textContent = confirmation;
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Revient au réglage enregistré après un essai, sinon à celui d'avant le dernier enregistrement. */
function revenir() {
  if (reglageModifie) {
    return afficherResultat('annuler_essai', {}, 'Essai annulé, retour au réglage enregistré.');
  }
  return afficherResultat('revenir_au_precedent', {}, 'Réglage précédent remis en service.');
}

/** Affiche le réglage enregistré à l'ouverture de la fenêtre. */
async function ouvrir() {
  try {
    const etat = await demander('lire_etat');
    afficherEtat(etat);
    message.textContent = etat.barre_presente ? '' : "La barre n'est pas détectée. Allumez-la, puis rouvrez cette fenêtre.";
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Ouvre l'à propos avec la version du logiciel, sans le zéro final. */
async function ouvrirAPropos() {
  document.getElementById('version').textContent = (await getVersion()).replace(/\.0$/, '');
  fenetreAPropos.showModal();
}

document.addEventListener('input', prevoirEssai);
document.getElementById('ouvrir-a-propos').addEventListener('click', ouvrirAPropos);
boutonEnregistrer.addEventListener('click', () => afficherResultat('enregistrer', { reglage: lireReglageAffiche() }, 'Réglage enregistré.'));
boutonRevenir.addEventListener('click', revenir);
ouvrir();
