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
const listeProfils = document.getElementById('profil');
const boutonNommer = document.getElementById('nommer-profil');
const boutonSupprimer = document.getElementById('supprimer-profil');
const fenetreNom = document.getElementById('nom-du-profil');
const champNom = document.getElementById('nom');
let profilsFournis = [];
let profilsPersonnels = {};
let minuterieEssai = null;
let reglageModifie = false;
let nombreDeDeplacements = 0;
let travailEnCours = Promise.resolve();

/** Écrit un gain avec son signe. */
function ecrireGain(gain) {
  const signe = gain > 0 ? '+' : gain < 0 ? '−' : '';
  return signe + Math.abs(gain).toFixed(1);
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

/** Crée le choix d'un profil dans la liste. */
function creerChoix(origine, nom) {
  const choix = new Option(nom, `${origine}:${nom}`);
  choix.dataset.nom = nom;
  return choix;
}

/** Remplit la liste avec les profils de l'utilisateur et ceux fournis. */
function listerProfils() {
  const personnels = Object.keys(profilsPersonnels).map((nom) => creerChoix('personnel', nom));
  document.getElementById('profils-personnels').replaceChildren(...personnels);
  document.getElementById('profils-fournis').replaceChildren(...profilsFournis.map(({ nom }) => creerChoix('fourni', nom)));
}

/** Dit si deux timbres ont les mêmes dix valeurs. */
function memesBandes(bandes, autresBandes) {
  return bandes.every((gain, rang) => gain === autresBandes[rang]);
}

/** Trouve le profil qui correspond aux curseurs, ou rien. */
function reconnaitreProfil({ puissance, bandes }) {
  const personnel = Object.entries(profilsPersonnels)
    .find(([, profil]) => profil.puissance === puissance && memesBandes(profil.bandes, bandes));
  if (personnel) {
    return `personnel:${personnel[0]}`;
  }
  const fourni = profilsFournis.find((profil) => memesBandes(profil.bandes, bandes));
  return fourni ? `fourni:${fourni.nom}` : '';
}

/** Montre dans la liste le profil qui correspond aux curseurs. */
function montrerProfil() {
  listeProfils.value = reconnaitreProfil(lireReglageAffiche());
  boutonSupprimer.disabled = !listeProfils.value.startsWith('personnel:');
}

/** Place tous les curseurs sur un réglage. */
function placerReglage({ puissance, bandes }) {
  curseurPuissance.value = puissance;
  listerCurseursDeBande().forEach((curseur, rang) => { curseur.value = bandes[rang]; });
}

/** Fait entendre le profil choisi ; un profil fourni garde la puissance affichée. */
function choisirProfil() {
  const nom = listeProfils.selectedOptions[0].dataset.nom;
  const personnel = listeProfils.value.startsWith('personnel:');
  const bandes = personnel ? null : profilsFournis.find((profil) => profil.nom === nom).bandes;
  placerReglage(personnel ? profilsPersonnels[nom] : { puissance: curseurPuissance.value, bandes });
  prevoirEssai();
}

/** Demande un changement des profils, puis met la liste à jour. */
async function changerProfils(commande, parametres, confirmation) {
  try {
    profilsPersonnels = await demander(commande, parametres);
    listerProfils();
    montrerProfil();
    message.textContent = confirmation;
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Ouvre la demande de nom, avec celui du profil personnel affiché. */
function demanderNom() {
  champNom.value = listeProfils.value.startsWith('personnel:') ? listeProfils.selectedOptions[0].dataset.nom : '';
  fenetreNom.returnValue = '';
  fenetreNom.showModal();
  champNom.focus();
}

/** Garde le réglage affiché sous le nom donné. */
function garderProfil() {
  if (fenetreNom.returnValue === 'garder') {
    changerProfils('garder_profil', { nom: champNom.value, reglage: lireReglageAffiche() }, 'Profile kept.');
  }
}

/** Supprime le profil affiché ; le son et les curseurs ne bougent pas. */
function supprimerProfil() {
  changerProfils('supprimer_profil', { nom: listeProfils.selectedOptions[0].dataset.nom }, 'Profile deleted. The sound has not changed.');
}

/** Affiche l'état renvoyé par l'application. */
function afficherEtat(etat) {
  if (!zoneBandes.children.length) {
    etat.frequences.forEach(creerBande);
  }
  placerCurseur(curseurPuissance, etat.limites_puissance, etat.reglage.puissance);
  listerCurseursDeBande().forEach((curseur, rang) => placerCurseur(curseur, etat.limites_bande, etat.reglage.bandes[rang]));
  profilsFournis = etat.profils_fournis;
  profilsPersonnels = etat.profils_personnels;
  listerProfils();
  montrerProfil();
  ecrireValeurs();
  reglageModifie = false;
  boutonEnregistrer.disabled = !etat.barre_presente;
  listeProfils.disabled = !etat.barre_presente;
  boutonNommer.disabled = false;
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
    message.textContent = 'Preview only, not saved yet.';
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Attend une pause du curseur avant de faire entendre le réglage. */
function prevoirEssai() {
  ecrireValeurs();
  montrerProfil();
  reglageModifie = true;
  nombreDeDeplacements += 1;
  boutonRevenir.disabled = boutonEnregistrer.disabled;
  clearTimeout(minuterieEssai);
  minuterieEssai = setTimeout(essayerReglageAffiche, DELAI_AVANT_ESSAI);
}

/** Lance une commande et affiche le réglage qui en résulte, sauf si un curseur a bougé entre-temps. */
async function afficherResultat(commande, parametres, confirmation) {
  clearTimeout(minuterieEssai);
  const deplacementsAuDepart = nombreDeDeplacements;
  try {
    const etat = await demander(commande, parametres);
    if (nombreDeDeplacements === deplacementsAuDepart) {
      afficherEtat(etat);
      message.textContent = confirmation;
    }
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Revient au réglage enregistré après un essai, sinon à celui d'avant le dernier enregistrement. */
function revenir() {
  if (reglageModifie) {
    return afficherResultat('annuler_essai', {}, 'Changes discarded, back to your saved settings.');
  }
  return afficherResultat('revenir_au_precedent', {}, 'Previous settings restored.');
}

/** Affiche le réglage enregistré à l'ouverture de la fenêtre. */
async function ouvrir() {
  try {
    const etat = await demander('lire_etat');
    afficherEtat(etat);
    message.textContent = etat.barre_presente ? '' : "Soundbar not found. Turn it on, then reopen this window.";
  } catch (erreur) {
    message.textContent = erreur;
  }
}

/** Ouvre l'à propos avec la version du logiciel, sans le zéro final. */
async function ouvrirAPropos() {
  document.getElementById('version').textContent = (await getVersion()).replace(/\.0$/, '');
  fenetreAPropos.showModal();
}

curseurPuissance.addEventListener('input', prevoirEssai);
zoneBandes.addEventListener('input', prevoirEssai);
listeProfils.addEventListener('change', choisirProfil);
boutonNommer.addEventListener('click', demanderNom);
fenetreNom.addEventListener('close', garderProfil);
boutonSupprimer.addEventListener('click', supprimerProfil);
document.getElementById('ouvrir-a-propos').addEventListener('click', ouvrirAPropos);
boutonEnregistrer.addEventListener('click', () => afficherResultat('enregistrer', { reglage: lireReglageAffiche() }, 'Settings saved.'));
boutonRevenir.addEventListener('click', revenir);
ouvrir();
