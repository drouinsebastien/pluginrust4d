# Test d'intégration RabbitMQ avec 4D / tool4d

Projet de démonstration et de test du [plugin RabbitMQ](../Plugins_src/rabbitmq-4d/README.md).
Il permet d'utiliser un formulaire dans 4D ou de lancer un scénario automatisé
avec tool4d Windows 21.2 LTS. Le script ne compile pas le plugin et n'installe
pas RabbitMQ automatiquement.

Pour écrire du code 4D utilisant le plugin, consulter le
[guide développeur 4D](../Plugins_src/rabbitmq-4d/GUIDE-4D.md).
Il comprend un exemple de
[consommation native](../Plugins_src/rabbitmq-4d/GUIDE-4D.md#7-consommation-native-continue)
avec la méthode projet `rabbitmqConsumerWorker`.

Après une mise à jour du plugin, quitter 4D et remplacer le bundle
complet `rabbitmq-4d-test\Plugins\rabbitmq-4d.bundle` par celui construit dans
`Plugins_src\rabbitmq-4d\rabbitmq-4d.bundle`, puis rouvrir le projet. Ne pas
remplacer uniquement le manifeste ou uniquement la DLL.

## Démarrer RabbitMQ avec Docker

Avec Docker Desktop démarré, créer un conteneur de test isolé depuis
PowerShell **une seule fois**. Choisir un mot de passe et le conserver pour la
configuration 4D :

```powershell
$secret = Read-Host "Mot de passe RabbitMQ" -AsSecureString
$env:RABBITMQ_DEFAULT_PASS = [System.Net.NetworkCredential]::new('', $secret).Password
docker run -d --name rabbitmq-4d-local `
  -p 127.0.0.1:5672:5672 -p 127.0.0.1:15672:15672 `
  -e RABBITMQ_DEFAULT_USER=rabbit4dtest -e RABBITMQ_DEFAULT_PASS `
  rabbitmq:4.1-management
Remove-Item Env:\RABBITMQ_DEFAULT_PASS
```

Les ports sont accessibles uniquement sur localhost. Vérifier la disponibilité
après quelques secondes (réessayer si le serveur démarre encore) :

```powershell
docker exec rabbitmq-4d-local rabbitmq-diagnostics -q ping
```

Dans `config.local.json`, utiliser `host` : `127.0.0.1`, `port` : `5672`,
`username` : `rabbit4dtest`, le mot de passe choisi et `vhost` : `/`. L'interface
de gestion est accessible sur <http://localhost:15672> avec ces identifiants.
Si les ports sont déjà utilisés, adapter les ports hôtes dans `docker run`
et le port AMQP dans la configuration.

Pour arrêter puis redémarrer ce même conteneur :

```powershell
docker stop rabbitmq-4d-local
docker start rabbitmq-4d-local
```

Si le conteneur `rabbitmq-4d-local` existe déjà, utiliser `docker start`
plutôt que de relancer `docker run`. Son nom, son utilisateur et son mot de
passe existants ne sont pas modifiés par un redémarrage.

Les identifiants sont définis à la création du conteneur ; les changer dans
l'environnement ne modifie pas un conteneur existant. Ses données persistent
à l'arrêt, mais sont perdues si le conteneur est supprimé. Ce serveur est
réservé aux tests ; la connexion AMQP du plugin n'utilise pas TLS.

## Configuration de la base de test

Le fichier est `rabbitmq-4d-test\config.local.json`, à la racine de la base de
test, à côté du dossier `Project`. Ce chemin est lu automatiquement par
`rabbitmqDemo`, `rabbitmqConsumerDemo` et `rabbitmqTest` : aucune variable
`$configPath` n'est à renseigner dans 4D.

Si le fichier n'existe pas, copier `config.example.json` dans le même dossier
et renommer la copie `config.local.json`. Ne pas remplacer un fichier existant
qui contient déjà les bons identifiants. Modifier la copie dans un éditeur
de texte ; par exemple pour le conteneur ci-dessus :

```json
{
  "isolated_server": true,
  "connection": {
    "host": "127.0.0.1",
    "port": 5672,
    "username": "rabbit4dtest",
    "password": "MOT_DE_PASSE_CHOISI",
    "vhost": "/",
    "auto_reconnect": false
  },
  "queue_prefix": "rabbitmq4d.tool4d-test",
  "test_login_refusal": false
}
```

Remplacer `MOT_DE_PASSE_CHOISI` par le mot de passe réel du compte existant.
Si le mot de passe est inconnu, il faut retrouver ou réinitialiser celui du
compte RabbitMQ avant de l'utiliser ; il ne se déduit pas de son nom.
`isolated_server: true` est une confirmation manuelle que le serveur est
réservé aux tests, pas une vérification automatique. `queue_prefix` et
`test_login_refusal` servent au scénario tool4d ; le formulaire utilise son
propre nom de queue.

Ce fichier contient un secret : ne pas le partager ni le committer. Il est
ignoré par Git. La configuration complète de l'API est décrite dans le
[README du plugin](../Plugins_src/rabbitmq-4d/README.md).
Pour essayer la reconnexion du consommateur, passer `auto_reconnect` à
`true` dans `connection`, puis démarrer le formulaire après installation du
nouveau bundle. Cette option est facultative et désactivée par défaut.

## Formulaire de publication fiable et de topologie

1. Démarrer le serveur de test et vérifier `config.local.json`, notamment
   `isolated_server: true`. Ouvrir le projet dans 4D, puis exécuter la méthode
   projet `rabbitmqFeaturesDemo`. Si elle n'apparaît pas, rouvrir le projet.
2. Cliquer sur **1. Connecter**. Ce formulaire active la reconnexion pour sa
   connexion, sans modifier le fichier de configuration. L'état et le numéro
   de tentative sont actualisés automatiquement.
3. Choisir le type des deux exchanges : `direct`, `topic` ou `fanout` (par
   défaut `direct`). Cliquer sur **2. Déclarer queue**, **3. Déclarer source**,
   **4. Déclarer destination**, **5. Lier la queue** et **6. Lier les exchanges**.
   Garder le même type pendant ce test ; la clé de liaison est `demo`.
4. Cliquer sur **7. Publier fiable**, puis **8. Lire** et **9. Acquitter**.
   **Tester non-routé** publie avec une clé unique sans queue correspondante
   sur l'exchange par défaut : l'erreur `unroutable` est attendue. La dernière
   réponse JSON apparaît en bas de la fenêtre.
5. Pour nettoyer, lire et acquitter tous les messages, puis cliquer sur
   **Délier queue**, **Délier exchanges**, **Supprimer queue**, **Supprimer
   source** et **Supprimer destination**. Les suppressions utilisent les
   options protectrices : elles refusent notamment une queue non vide.

La queue et les exchanges ont des noms uniques, sont durables et restent sur
le serveur si on ferme sans les supprimer. Une suppression refusée peut fermer
le canal : attendre la reconnexion et lire le JSON avant de poursuivre.

Pour voir la reconnexion, interrompre puis redémarrer **uniquement votre
serveur de test isolé** pendant que le formulaire est connecté. L'état passe
par `reconnecting`, puis `connected` si la reprise réussit ; après cinq essais,
il indique `reconnect_failed`. Un message lu sans ACK peut être redélivré.
Un ancien tag est invalidé et une opération incertaine n'est pas rejouée.
Ce formulaire utilise `GET` ; le formulaire `rabbitmqConsumerDemo` permet
quant à lui d'observer la reprise d'un consommateur natif.

## Formulaire de consommation native

1. Démarrer RabbitMQ et vérifier `config.local.json` pour le serveur de test
   isolé. Installer la version du bundle qui contient les commandes de
   consommation native, puis ouvrir le projet dans 4D.
2. Dans l'explorateur de méthodes, ouvrir et exécuter la méthode projet
   `rabbitmqConsumerDemo`. Si la méthode n'apparaît pas, quitter 4D et
   rouvrir le projet.
3. Cliquer sur **1. Démarrer**, puis attendre que l'état indique **En écoute**.
   Le processus déclare la queue affichée et s'abonne avec `basic.consume`.
4. Saisir un message puis cliquer sur **2. Publier**, autant de fois que
   souhaité. Le nombre de messages et le dernier message reçu sont actualisés
   automatiquement ; il n'est pas nécessaire de cliquer sur Lire.
5. Cliquer sur **Arrêter** et attendre l'état **Arrêté**. Le bouton **Fermer**
   demande aussi l'arrêt avant de fermer la fenêtre.

La démonstration acquitte automatiquement les messages après réception : ils
sont consommés. Utiliser uniquement des messages et un serveur de test.
La queue porte un nom unique par fenêtre, reste durable après fermeture et
peut être supprimée manuellement dans l'interface RabbitMQ. Les erreurs du
consommateur et les réponses de publication sont affichées dans la fenêtre.
Le nombre et le dernier message sont réinitialisés à chaque démarrage.
Le nombre indique les messages reçus, pas une confirmation de leurs ACK : le
compteur est mis à jour avant l'envoi de l'acquittement. En cas d'erreur
d'ACK, consulter le message d'erreur ; le résultat côté serveur peut être
incertain.

Le consommateur utilise un processus 4D et une connexion distincte du
producteur. Les appels réseau restent synchrones ; en mode interprété
coopératif, une connexion lente peut temporairement bloquer l'interface. La
reconnexion après une erreur est manuelle par défaut. Si `auto_reconnect` est
activé, le formulaire attend la reprise et le plugin réabonne le consommateur.
Si les cinq tentatives échouent, consulter l'erreur et redémarrer manuellement.
Si le processus est interrompu anormalement, le formulaire conseille
de redémarrer 4D pour libérer une éventuelle connexion.

### Comprendre les états et les erreurs

- **Démarrage en cours** : attendre la connexion, la déclaration de la queue et
  l'abonnement. Une erreur s'affiche si l'une de ces étapes échoue.
- **En écoute** : les messages publiés sur la queue affichée peuvent être
  reçus. Une publication confirmée ne garantit pas le routage ; le compteur
  permet de constater la réception.
- **Arrêt en cours** : attendre la fin de l'appel réseau et la fermeture.
  La fenêtre ne se ferme qu'après l'arrêt demandé ; en cas d'erreur de
  fermeture, elle reste ouverte pour afficher l'erreur.
- **Reconnexion automatique en cours** : si l'option est activée, rétablir
  RabbitMQ et attendre la reprise. Un avertissement peut rester affiché : un
  ACK interrompu peut avoir un résultat incertain et n'est pas rejoué.
- **Erreur du consommateur** : lire le détail dans la zone de résultat,
  corriger la cause et redémarrer manuellement.
- **Commande inconnue** : quitter 4D, vérifier que le bundle installé est bien
  la version avec `CONSUME`, `NEXT` et `CANCEL`, puis rouvrir le projet.

## Formulaire de lecture ponctuelle

1. Démarrer RabbitMQ et vérifier que `config.local.json` est configuré pour
   ce serveur de test isolé, avec `isolated_server: true`.
2. Ouvrir `Project\rabbitmq-test.4DProject` dans 4D. Si le projet était déjà
   ouvert pendant l'ajout du formulaire, le fermer puis le rouvrir.
3. Dans l'explorateur de méthodes de 4D, ouvrir et exécuter la méthode projet
   `rabbitmqDemo`. La fenêtre de démonstration s'ouvre.
4. Cliquer sur **1. Connecter**, puis **2. Déclarer la queue**. Modifier
   éventuellement le message et cliquer sur **3. Publier**, puis sur
   **4. Lire un message**. Le message reçu et la dernière réponse JSON du
   plugin apparaissent dans la fenêtre.
5. Cliquer sur **5. Acquitter** avant de lire un autre message. Une nouvelle
   lecture indique si la queue est vide. Fermer la fenêtre ou cliquer sur
   **Déconnecter** pour fermer la connexion.

La queue porte un nom unique affiché dans la fenêtre. Elle est durable et reste
sur le serveur après la démonstration : la supprimer si nécessaire dans
l'interface de gestion RabbitMQ. Un message lu mais non acquitté revient dans
la queue à la déconnexion. Une publication confirmée ne garantit pas que le
message a été routé vers une queue.

### En cas de problème

- **Le formulaire ou la méthode n'apparaît pas** : vérifier que le bon projet
  est ouvert, puis le rouvrir dans 4D après l'ajout des fichiers.
- **Fichier de configuration introuvable** : placer `config.local.json` à la
  racine de `rabbitmq-4d-test`, pas dans `Project` ni dans `Plugins`.
- **Échec de connexion** : démarrer le conteneur existant, attendre que
  RabbitMQ soit prêt, puis vérifier l'adresse, le port AMQP, le vhost et les
  identifiants. Consulter la dernière réponse JSON affichée dans le formulaire.
- **Erreur de commande ou commande inconnue dans 4D** : vérifier la présence
  du bundle complet dans `rabbitmq-4d-test\Plugins`, puis rouvrir le projet.
- **Impossible de lire un second message** : acquitter d'abord le message déjà
  lu, ou se déconnecter pour le remettre en queue.

## Lancer le test automatique depuis 4D

Ouvrir `Project\rabbitmq-test.4DProject` dans 4D, puis ouvrir et exécuter la
méthode projet `rabbitmqTest`. Si le projet était déjà ouvert lors de l'ajout
de cette méthode, le fermer et le rouvrir pour la charger. RabbitMQ doit être
en cours d'exécution et `config.local.json` configuré comme indiqué ci-dessus,
avec `isolated_server: true` uniquement pour un serveur de test isolé.

Une boîte de dialogue indique le succès ou l'étape et l'erreur rencontrées.
Le test déclare une queue durable de nom unique, publie un message, le lit,
l'acquitte et vérifie que la queue est vide. La queue reste sur le serveur et
peut être supprimée manuellement après le test. La méthode `rabbitmqSmoke`
reste disponible pour le scénario complet automatisé ci-dessous.

## Scénario automatisé tool4d : lecture ponctuelle

1. Disposer de tool4d et d'un serveur RabbitMQ **de test isolé** accessible en
   AMQP (port 5672 par défaut, pas le port HTTP de management). Ne jamais cibler
   un serveur de production. Le compte doit pouvoir déclarer, publier et lire
   dans le vhost choisi. `guest` n'est généralement autorisé que localement.
2. Construire le plugin, puis copier son bundle
   complet dans `rabbitmq-4d-test\Plugins\rabbitmq-4d.bundle`, notamment
   `Contents\Windows64\rabbitmq-4d.4DX` et `Contents\Resources\manifest.json`.
   Le script ne modifie jamais les sources du plugin.
3. Depuis la racine du dépôt :

   ```powershell
   # Seulement si config.local.json n'existe pas déjà :
   Copy-Item .\rabbitmq-4d-test\config.example.json .\rabbitmq-4d-test\config.local.json -ErrorAction Stop
   # Renseigner host, port, username, password, vhost et confirmer isolated_server: true.
   .\rabbitmq-4d-test\run.ps1
   # Autre emplacement de tool4d :
   .\rabbitmq-4d-test\run.ps1 -Tool4DPath 'C:\mon-tool4d\tool4d.exe' -TimeoutSeconds 180
   ```

   `isolated_server` est désactivé dans l'exemple. `isolated_server: true` est une confirmation explicite de l'isolation, pas
   une détection du serveur. Ne pas committer la configuration contenant des
   secrets. Le fichier intermédiaire `config.run.json` est supprimé à la fin.
   Après une interruption brutale, supprimer ce fichier avant de relancer.

Ce scénario teste `GET` et `ACK`, pas le consommateur `basic.consume`. Le
runner invoque réellement tool4d avec `--project`, `--dataless`,
`--skip-onstartup`, `--startup-method rabbitmqSmoke` et `--user-param`.
Il attend sa terminaison, refuse les résultats anciens/incomplets et appelle
automatiquement `verify.ps1`. Un succès nécessite le message `OK`, pas simplement
un code de sortie tool4d égal à zéro. Les sorties restent dans `tool4d*.log`
et le rapport dans `result.json`, tous ignorés par Git.

Vérification indépendante d'un rapport :

```powershell
.\rabbitmq-4d-test\verify.ps1 -ResultPath .\rabbitmq-4d-test\result.json
```

## Contrôles

- Connexion JSON et identifiant Text non vide ; déclaration durable d'une queue
  au nom unique (`queue_prefix` + UUID), initialement vide.
- Publication dans l'exchange par défaut (`""`) avec la queue comme routing key.
- Lecture exacte de texte Unicode (accents, chinois, emoji, CRLF), delivery tag
  Text valide (numérique, ou avec une portée si la reconnexion est activée),
  ACK de ce tag puis lecture vide (`message: null`).
- Deuxième publication/lecture, fermeture **sans ACK**, reconnexion et
  relecture du même texte : vérifie que GET n'acquitte pas automatiquement.
  ACK sur la nouvelle connexion, lecture vide et fermeture.
- Refus d'un identifiant fermé et d'un identifiant inventé.
- Facultatif : `test_login_refusal: true` tente un utilisateur inexistant à
  nom unique. Le refus doit être `ok: false`. Aucun type d'erreur particulier
  n'est présumé ; consulter le rapport pour distinguer refus d'authentification
  et panne réseau. Le serveur doit rester disponible pendant ce contrôle.

Toutes les entrées des commandes du plugin sont des **variables 4D Text**
pour leurs paramètres `&T`, jamais des littéraux ni des expressions. Les
réponses JSON sont vérifiées strictement (`ok` booléen, contenu, ordre des étapes,
absence d'étapes manquantes). GET est réessayé jusqu'à 50 fois avec une pause
d'environ 100 ms pour tolérer l'acheminement/requeue asynchrone.

La queue durable reste sur le serveur : ce scénario ne la supprime pas.
La supprimer manuellement sur le serveur isolé après le test (nom dans le
rapport). Une interruption peut également y laisser un message non acquitté.
Ce scénario vérifie la déclaration demandée, mais pas la persistance après
redémarrage du serveur, ni la durabilité des messages.

## État de validation

Le 26 novembre 2026, le scénario de 18 étapes a réussi avec tool4d 21.2 LTS
Windows et RabbitMQ 4.1.8 dans un conteneur Docker isolé sur localhost.
Il couvre uniquement les comportements listés ci-dessus, pas toutes les
configurations ni les fonctionnalités de RabbitMQ.

Le formulaire a été chargé et des copies des méthodes de ses boutons ont été
exécutées hors écran avec tool4d 21.2 et RabbitMQ : connexion, déclaration,
publication, lecture, blocage d'une seconde lecture avant acquittement,
acquittement, lecture vide et déconnexion. tool4d ne permet pas de tester
l'ouverture de la fenêtre ni les clics graphiques ; ces interactions restent
à vérifier dans 4D.

Le formulaire de consommation native a été chargé sous tool4d 21.2 avec
RabbitMQ. Des copies des méthodes de ses boutons ont été exécutées hors écran
pour vérifier le démarrage, la publication, la réception, l'arrêt et le
redémarrage ; les erreurs de connexion et l'interruption d'un processus ont
également été vérifiées. L'ouverture de la fenêtre, les clics et
l'actualisation graphique restent à vérifier dans l'interface 4D.

Le test Rust `rabbitmq_consumer_integration` couvre notamment l'attente limitée,
le prefetch, ACK, NACK, la remise en queue à l'annulation et l'arrêt du
consommateur côté serveur. Voir la [référence du plugin](../Plugins_src/rabbitmq-4d/README.md#tests)
pour son exécution sur un serveur de test isolé.

Les nouvelles commandes de topologie, la publication fiable (y compris une
erreur de routage), et la reprise du processus consommateur après arrêt et
redémarrage d'un conteneur jetable ont aussi été testées hors écran avec
tool4d 21.2. L'interface graphique et ses clics ne sont pas testés par tool4d.
Le formulaire `RabbitMQFeatures` a également été chargé et les copies de ses
méthodes objet ont été exécutées hors écran avec RabbitMQ et tool4d 21.2 ;
ses interactions graphiques restent à vérifier dans 4D.
