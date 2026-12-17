# Pendu Duel 4D

Plugin Rust pour 4D Server et ses clients Windows x64, inspire de Tetris
Duel. Plusieurs parties independantes a deux joueurs sont possibles. La
synchronisation utilise une methode 4D `executedOnServer` et ne necessite
aucun port de jeu supplementaire.

## Installation

Installer Rust, la cible `x86_64-pc-windows-msvc` et les outils MSVC, puis :

```powershell
.\pendu-4d\build-package.ps1
```

Le script construit `pendu-4d.bundle` et l'installe dans `demo\Plugins`.
Fermer les instances 4D avant de remplacer le plugin. Ouvrir
`demo\Project\PenduDuel.4DProject` avec 4D Server 20 LTS ou plus recent,
puis connecter deux clients Windows x64 au meme serveur. La fenetre s'ouvre
au demarrage ; **Partie > Jouer** permet de la rouvrir. Verifier que
l'identifiant de plugin `15018` est libre dans votre installation.

Pour integrer le plugin ailleurs, installer le bundle sur le serveur et les
clients, puis reprendre les methodes `Pendu_Start`, `Pendu_Pump`,
`Pendu_PumpError` et `Pendu_Server`. Conserver l'attribut
`executedOnServer` : le relais remplace l'identifiant transmis par le client
par un UUID propre au processus serveur jumele. Les sessions clientes
distantes sont necessaires ; les commandes bas niveau doivent etre protegees
par le projet hote contre les appels non autorises.

## Jouer

Dans la salle d'attente, fleches haut/bas pour selectionner un joueur,
Entree pour inviter ou accepter, R pour refuser ou annuler. L'invitant
choisit le mot secret (2 a 24 lettres A-Z sans accents), puis valide avec
Entree. La saisie apparait masquee. L'invite propose des lettres au clavier :
il gagne en decouvrant toutes les lettres ; apres six erreurs, l'invitant
gagne et le mot est revele. Le mot n'est pas transmis au joueur qui devine
avant la fin de la partie, sauf les lettres qu'il a trouvees.

Echap ferme la fenetre et abandonne la partie. Apres une partie, R revient
a la salle d'attente. Un joueur sans synchronisation pendant 10 secondes
est considere deconnecte lors de la prochaine requete ; un ralentissement
prolonge peut donc provoquer une defaite. Les parties et invitations sont
en memoire et disparaissent au redemarrage du serveur.

## Verification

```powershell
cargo test --locked --manifest-path .\pendu-4d\Cargo.toml
cargo clippy --locked --manifest-path .\pendu-4d\Cargo.toml --all-targets -- -D warnings
```

La methode `Pendu_Smoke` teste l'API du plugin dans tool4d sans interface.
Elle ne remplace pas un essai avec deux clients 4D reels.
