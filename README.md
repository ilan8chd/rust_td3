# 🦀 Loglyzer - Production-Ready Log Analyzer

Un analyseur de logs en ligne de commande écrit en Rust, créé dans le cadre du TD Rust CLI Workshop.

## 📋 Fonctionnalités

- ✅ **Parsing de logs** : Analyse des fichiers de logs avec format timestamp, level et message
- ✅ **Filtrage avancé** : Par niveau (errors-only), par contenu (search)
- ✅ **Formats de sortie multiples** : Text (avec tableaux), JSON, CSV
- ✅ **Statistiques détaillées** : Comptage par niveau, top erreurs les plus fréquentes
- ✅ **Performance** : Traitement parallèle automatique pour les gros fichiers (>10MB)
- ✅ **CLI professionnel** : Aide complète, validation des arguments, messages d'erreur clairs

## 🚀 Installation

### Prérequis
- Rust 1.70+ ([installer Rust](https://rustup.rs/))

### Compilation
```bash
git clone https://github.com/ton-username/loglyzer.git
cd loglyzer
cargo build --release
```

L'exécutable sera dans `target/release/loglyzer`

## 📖 Utilisation

### Exemples de base

```bash
# Analyse simple
cargo run -- sample.log

# Afficher seulement les erreurs
cargo run -- sample.log --errors-only

# Format JSON
cargo run -- sample.log --format json

# Top 10 erreurs les plus fréquentes
cargo run -- sample.log --top 10

# Rechercher dans les logs
cargo run -- sample.log --search "database"

# Mode verbeux avec statistiques de performance
cargo run --release -- sample.log --verbose

# Forcer le traitement parallèle
cargo run --release -- sample.log --parallel
```

### Options disponibles

```
Usage: loglyzer [OPTIONS] <FILE>

Arguments:
  <FILE>  Path to the log file to analyze

Options:
  -f, --format <FORMAT>      Output format [default: text] [possible values: text, json, csv]
  -e, --errors-only          Show only errors (ERROR level logs)
  -v, --verbose              Verbose output
  -t, --top <TOP>            Number of top errors to show [default: 5]
  -s, --search <SEARCH>      Search for logs containing specific text
  -p, --parallel             Force parallel processing regardless of file size
  -h, --help                 Print help
  -V, --version              Print version
```

## 📊 Format des logs supporté

Le format attendu est :
```
YYYY-MM-DD HH:MM:SS [LEVEL] Message
```

Exemple :
```
2024-01-15 10:30:45 [INFO] Application started
2024-01-15 10:31:15 [ERROR] Failed to connect to API: timeout
```

Niveaux supportés : `INFO`, `WARNING`, `ERROR`, `DEBUG`

## 🏗️ Architecture

### Structure du projet
```
loglyzer/
├── src/
│   └── main.rs          # Code principal
├── sample.log           # Fichier de test
├── Cargo.toml           # Dépendances
└── README.md
```

### Dépendances principales
- `clap` : Parsing d'arguments CLI
- `regex` : Extraction de patterns dans les logs
- `serde` + `serde_json` : Sérialisation JSON
- `prettytable-rs` : Affichage de tableaux
- `rayon` : Traitement parallèle

## 🎯 Parties du TD implémentées

- ✅ **Partie 1** : CLI Basics & Argument Parsing
- ✅ **Partie 2** : File I/O & Log Parsing
- ✅ **Partie 3** : Structured Output & Data Analysis
- ✅ **Partie 4** : Performance Optimization with Parallel Processing

## 📝 Exemple de sortie

```
📊 Log Analysis Results
========================

Total entries: 10

Breakdown by level:
+----------+-------+------------+
| Level    | Count | Percentage |
+----------+-------+------------+
| Info     | 6     | 60.0%      |
| Error    | 2     | 20.0%      |
| Warning  | 2     | 20.0%      |
+----------+-------+------------+

Top errors:
+--------------------------------------+-------------+
| Error Message                        | Occurrences |
+--------------------------------------+-------------+
| Failed to connect to API: timeout    | 1           |
| Database query failed: syntax error  | 1           |
+--------------------------------------+-------------+
```

## 🧪 Tests

```bash
# Exécuter avec le fichier d'exemple
cargo run -- sample.log

# Version optimisée
cargo run --release -- sample.log --verbose

# Tester tous les formats
cargo run -- sample.log --format text
cargo run -- sample.log --format json
cargo run -- sample.log --format csv
```

## 📚 Ressources

- [Documentation Rust](https://doc.rust-lang.org/)
- [The Rust CLI Book](https://rust-cli.github.io/book/)
- [clap Documentation](https://docs.rs/clap)

## 👨‍💻 Auteur

TD réalisé dans le cadre du cours Rust CLI Workshop (3 heures).

## 📄 Licence

Ce projet est à but éducatif.