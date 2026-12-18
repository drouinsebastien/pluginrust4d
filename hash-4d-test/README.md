# Hash 4D - base de demonstration

Base 4D (mode projet) qui utilise le plugin **Hash 4D** (`Plugins\hash-4d.bundle`) : 142 fonctions de hachage, checksums, HMAC et PBKDF2. Le code source du plugin est dans `..\Plugins_src\hash-4d`.

## Lancer la base

Ouvrir `Project\Hash4DTest.4DProject` avec 4D (21 ou superieur). Le menu **Hash** propose :

- **Demo** : saisir un texte, calcule les 142 hashs et les copie dans le presse-papiers (`Hash_Demo`).
- **Auto-test** : verifie les 142 algorithmes (`Hash_Smoke`).

Auto-test en ligne de commande :

```powershell
tool4d.exe --project="Project\Hash4DTest.4DProject" --startup-method=Hash_Smoke --skip-onstartup --dataless
# sortie attendue : HASH_SMOKE_PASS 142
```

`Resources\hash-vectors.txt` contient le hash attendu de chaque algorithme pour l'entree `123456789` (une ligne `nom=hash`). Le smoke compare aussi la liste du plugin a ce fichier : un algorithme ajoute sans vecteur fait echouer le test.

## Utilisation

Deux commandes, parametre et resultat en JSON (texte) :

| Commande | Description |
|---|---|
| `HASH COMPUTE(json) : Text` | Calcule un hash, un HMAC, un PBKDF2 ou tous les hashs |
| `HASH ALGORITHMS : Text` | Liste des algorithmes : `{"ok":true,"algorithms":[{"name":"md5","hmac":true},...]}` |

### Exemples

```4d
var $r : Object

// Hash simple (texte UTF-8)
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "sha256"; text: "abc"})))
// $r.hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"

// CRC32 avec valeur decimale
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "crc32"; text: "123456789"})))
// $r.hash = "cbf43926" ; $r.decimal = "3421780262"

// Donnees binaires en hexadecimal, sortie en base64
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "md5"; hex: "616263"; format: "base64"})))

// HMAC
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "sha256"; op: "hmac"; key: "secret"; text: "abc"})))

// PBKDF2 (20 octets de sortie)
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "sha1"; op: "pbkdf2"; key: "password"; salt: "salt"; iterations: 4096; length: 20})))

// Hash d'un fichier (lu par blocs de 1 Mo)
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "blake3"; file: "C:\\data\\big.iso"})))

// Sortie de longueur variable (SHAKE, BLAKE3)
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({algo: "shake256"; text: "abc"; length: 16})))

// Tous les algorithmes d'un coup
$r:=JSON Parse(HASH COMPUTE(JSON Stringify({op: "all"; text: "abc"})))
// $r.hashes["sha1"], $r.hashes["crc-32-iso-hdlc"], ...
```

### Requete

| Champ | Description |
|---|---|
| `op` | `hash` (defaut), `hmac`, `pbkdf2`, `all` |
| `algo` | Nom ou alias (casse et ponctuation ignorees : `SHA-256` = `sha256`) |
| `text` / `hex` / `base64` | Donnees a hacher |
| `file` | Chemin d'un fichier (remplace les donnees) |
| `key` / `key_hex` / `key_base64` | Cle HMAC ou mot de passe PBKDF2 (une cle avec `op: "hash"` donne aussi un HMAC) |
| `salt` / `salt_hex` / `salt_base64` | Sel PBKDF2 |
| `iterations` | PBKDF2, defaut 10000 (max 10 000 000) |
| `length` | Octets de sortie : SHAKE, BLAKE3, PBKDF2 (defaut PBKDF2 : 32) |
| `format` | `hex` (defaut), `HEX`, `base64`, `base64url` |

### Reponse

```json
{"ok":true,"algo":"crc-32-iso-hdlc","hash":"cbf43926","bytes":4,"decimal":"3421780262"}
```

`decimal` n'apparait que pour les sorties de 8 octets ou moins. En cas d'erreur : `{"ok":false,"error":"..."}` — toujours tester `$r.ok`.

## Algorithmes disponibles (142)

La colonne HMAC indique si `hmac` et `pbkdf2` sont supportes.

### Hashs cryptographiques (50)

| Nom | Sortie (bits) | HMAC | Remarque |
|---|---|---|---|
| `md2`, `md4` | 128 | oui | obsoletes |
| `md5` | 128 | oui | casse, pas pour la securite |
| `sha1` | 160 | oui | casse pour les collisions |
| `sha224`, `sha256`, `sha384`, `sha512` | 224 a 512 | oui | SHA-2 |
| `sha512-224`, `sha512-256` | 224, 256 | oui | SHA-512/t |
| `sha3-224`, `sha3-256`, `sha3-384`, `sha3-512` | 224 a 512 | oui | SHA-3 (FIPS 202) |
| `keccak224`, `keccak256`, `keccak384`, `keccak512` | 224 a 512 | oui | Keccak original (Ethereum = `keccak256`) |
| `shake128`, `shake256` | 256, 512 (variable) | non | XOF |
| `blake2b-512`, `blake2s-256` | 512, 256 | oui | |
| `blake3` | 256 (variable) | non | XOF |
| `ripemd128`, `ripemd160`, `ripemd256`, `ripemd320` | 128 a 320 | oui | |
| `whirlpool` | 512 | oui | |
| `tiger`, `tiger2` | 192 | oui | |
| `sm3` | 256 | oui | norme chinoise |
| `streebog256`, `streebog512` | 256, 512 | oui | GOST R 34.11-2012 |
| `gost94-test`, `gost94-cryptopro` | 256 | oui | GOST R 34.11-94 (S-box test / CryptoPro) |
| `groestl224`, `groestl256`, `groestl384`, `groestl512` | 224 a 512 | oui | |
| `belt-hash` | 256 | oui | norme bielorusse |
| `shabal192`, `shabal224`, `shabal256`, `shabal384`, `shabal512` | 192 a 512 | oui | |
| `fsb160`, `fsb224`, `fsb256`, `fsb384`, `fsb512` | 160 a 512 | non | |

### CRC (69)

Sortie big-endian, `decimal` fourni. Noms du catalogue CRC RevEng : `crc-<largeur>-<nom>`.

- **CRC-8 (20)** : `crc-8-autosar`, `crc-8-bluetooth`, `crc-8-cdma2000`, `crc-8-darc`, `crc-8-dvb-s2`, `crc-8-gsm-a`, `crc-8-gsm-b`, `crc-8-hitag`, `crc-8-i-432-1`, `crc-8-i-code`, `crc-8-lte`, `crc-8-maxim-dow`, `crc-8-mifare-mad`, `crc-8-nrsc-5`, `crc-8-opensafety`, `crc-8-rohc`, `crc-8-sae-j1850`, `crc-8-smbus`, `crc-8-tech-3250`, `crc-8-wcdma`
- **CRC-16 (31)** : `crc-16-arc`, `crc-16-cdma2000`, `crc-16-cms`, `crc-16-dds-110`, `crc-16-dect-r`, `crc-16-dect-x`, `crc-16-dnp`, `crc-16-en-13757`, `crc-16-genibus`, `crc-16-gsm`, `crc-16-ibm-3740`, `crc-16-ibm-sdlc`, `crc-16-iso-iec-14443-3-a`, `crc-16-kermit`, `crc-16-lj1200`, `crc-16-m17`, `crc-16-maxim-dow`, `crc-16-mcrf4xx`, `crc-16-modbus`, `crc-16-nrsc-5`, `crc-16-opensafety-a`, `crc-16-opensafety-b`, `crc-16-profibus`, `crc-16-riello`, `crc-16-spi-fujitsu`, `crc-16-t10-dif`, `crc-16-teledisk`, `crc-16-tms37157`, `crc-16-umts`, `crc-16-usb`, `crc-16-xmodem`
- **CRC-32 (12)** : `crc-32-aixm`, `crc-32-autosar`, `crc-32-base91-d`, `crc-32-bzip2`, `crc-32-cd-rom-edc`, `crc-32-cksum`, `crc-32-iscsi` (CRC-32C), `crc-32-iso-hdlc` (CRC-32 zip/PNG/Ethernet), `crc-32-jamcrc`, `crc-32-mef`, `crc-32-mpeg-2`, `crc-32-xfer`
- **CRC-64 (6)** : `crc-64-ecma-182`, `crc-64-go-iso`, `crc-64-ms`, `crc-64-redis`, `crc-64-we`, `crc-64-xz`

Alias : `crc8` = `crc-8-smbus`, `crc16` = `crc-16-arc`, `crc32` et `crc32b` = `crc-32-iso-hdlc`, `crc32c` = `crc-32-iscsi`, `crc64` = `crc-64-xz`.

### Checksums et hashs non cryptographiques (23)

| Nom | Sortie (bits) | Remarque |
|---|---|---|
| `adler32` | 32 | zlib |
| `fletcher16`, `fletcher32` | 16, 32 | |
| `fnv1-32`, `fnv1a-32`, `fnv1-64`, `fnv1a-64` | 32, 64 | alias `fnv1` = `fnv1-32`, `fnv1a` et `fnv` = `fnv1a-32` |
| `xxh32`, `xxh64`, `xxh3-64`, `xxh3-128` | 32 a 128 | graine 0 ; alias `xxhash` = `xxh64`, `xxh3` = `xxh3-64` |
| `murmur3-32`, `murmur3-x86-128`, `murmur3-x64-128` | 32, 128 | graine 0 ; alias `murmur3` = `murmur3-32` |
| `siphash-1-3`, `siphash-2-4` | 64 | cle nulle ; alias `siphash` = `siphash-2-4` |
| `jenkins-oaat` | 32 | one-at-a-time |
| `djb2`, `djb2a` | 32 | |
| `sdbm` | 32 | |
| `loselose` | 32 | somme des octets |
| `sum8`, `xor8` | 8 | somme / XOR des octets |

Autres alias : `blake2b` = `blake2b-512`, `blake2s` = `blake2s-256`, `streebog` = `streebog256`, `gost` et `gost94` = `gost94-test`, `belt` = `belt-hash`, `sha512t224` = `sha512-224`, `sha512t256` = `sha512-256`.
