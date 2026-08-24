# Règles communes

Ces règles s'appliquent à **tous** les exercices, sauf mention contraire dans le sujet.

## Rendu

- Chaque exercice est un **projet Cargo indépendant** dans son dossier `exNN/`.
- Structure attendue :

```
rustNN/
├── ex00/
│   ├── Cargo.toml
│   └── src/main.rs   (ou src/lib.rs selon le sujet)
├── ex01/
│   ├── Cargo.toml
│   └── src/main.rs
└── ...
```

- Le nom du package dans `Cargo.toml` doit correspondre au nom de l'exercice (ex : `name = "ft_swap"`).
- Aucun fichier supplémentaire ne doit être rendu. Pas de `target/`, pas de `Cargo.lock` pour les bibliothèques.

## La Norme (version Rust)

- `cargo fmt --check` doit passer sans diff.
- `cargo clippy -- -D warnings` doit passer sans erreur.
- `cargo build --release` ne doit produire **aucun warning**.
- Une fonction fait au maximum **25 lignes**, accolades non comprises.
- Maximum **5 fonctions** par fichier `main.rs` (hors `mod tests`).
- Noms en `snake_case` pour les fonctions et variables, `PascalCase` pour les types.
- Pas de ligne de plus de **100 colonnes**.

## Interdits globaux

- **Aucune crate externe.** Uniquement la bibliothèque standard, sauf mention explicite dans le sujet.
- `unsafe` est interdit sauf dans le jour dédié.
- `unwrap()`, `expect()` et `panic!()` sont interdits **à partir de Rust 02**, sauf mention contraire.
- Pas de `.clone()` "de confort" : si un exercice porte sur l'ownership, le clone est considéré comme un contournement et vaut 0.
- Pas de `std::process::exit()` sauf demande explicite.

## Tests

À partir de **Rust 02**, chaque exercice doit contenir un module de tests :

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic() {
        assert_eq!(ft_max(&[1, 5, 3]), Some(&5));
    }
}
```

Minimum **3 tests** par fonction demandée, dont au moins un cas limite. `cargo test` doit passer.

## Erreurs

Si le programme prend des arguments et que ceux-ci sont invalides, il affiche un message d'erreur sur `stderr` et retourne un code de sortie non nul. Sauf mention contraire, le format du message est libre.

---

## Barème indicatif

| Élément                               | Poids        |
| ------------------------------------- | ------------ |
| Compilation sans warning              | éliminatoire |
| `cargo fmt` / `clippy`                | éliminatoire |
| Fonctionnalité correcte               | 60 %         |
| Respect des interdits du sujet        | éliminatoire |
| Tests unitaires (à partir de Rust 02) | 25 %         |
| Qualité des explications demandées    | 15 %         |

---

[← Index des sujets](./README.md)
