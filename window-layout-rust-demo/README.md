# Démonstration Window Layout Rust

Ouvrir `Project\WindowLayoutDemo.4DProject` avec 4D 20.7 ou ultérieur sous
Windows x64. La base ne contient pas de données métier ; si 4D demande un
fichier de données lors d'une copie, créer un fichier vide.
Le fichier `.4DD` fourni localement est ignoré par Git.

La fenêtre affiche quatre boutons. Les mêmes actions sont disponibles avec
Ctrl+Alt et une flèche. Déplacer la fenêtre vers un bord pour essayer la
détection automatique ; le bouton « État automatique » affiche son dernier
code de résultat.

Le fonctionnement, les codes d'erreur, les limites et la reconstruction du
plugin sont décrits dans `..\Plugins_src\window-layout-rust\README.md`.
Le démarrage et le placement ont été vérifiés avec 4D 21.3. Les raccourcis
et le glisser-déposer manuel restent à vérifier.
