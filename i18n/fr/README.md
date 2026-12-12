# bezotcorp-parsing

[English](../../README.md) · **Français**

Analyse de texte par curseur, extraction de chemins depuis des différences unifiées et validation syntaxique de dates.

## Installation

```toml
[dependencies]
bezotcorp-parsing = "0.1.0"
```

## Exemple

```rust
use bezotcorp_parsing::parse_unified_diff_touched_path_strings;

let diff = "--- a/src/lib.rs\n+++ b/src/lib.rs\n";

let paths = parse_unified_diff_touched_path_strings(diff);

assert_eq!(paths, vec!["src/lib.rs"]);
```

## Curseur de texte

`Cursor` conserve la position, la ligne et la colonne courantes.
Une position sauvegardée avec `CursorPosition` peut être restaurée.

## Différences unifiées

Les fonctions d’analyse extraient les chemins des en-têtes `+++ b/`
pris en charge et éliminent les doublons en conservant l’ordre initial.

Les suppressions de fichiers et les autres formats d’en-têtes
peuvent nécessiter un traitement complémentaire.

## Validation des dates

`parse_date` contrôle le format et les limites individuelles
des composantes d’une date.

Certaines combinaisons calendaires invalides, comme le 30 février,
peuvent être acceptées.

Utilisez `bezotcorp-calendar` pour une validation calendaire complète.

## Documentation

- [Documentation](../../documentation/TOC.md)

## Licence

[Apache-2.0](../../LICENSE)
