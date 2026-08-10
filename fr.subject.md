# Piscine Rust — Sujets style 42

_Recueil d'exercices progressifs inspiré du format des piscines 42 (C / Shell / Python)._

---

## Règles communes

Ces règles s'appliquent à **tous** les exercices, sauf mention contraire dans le sujet.

### Rendu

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

### La Norme (version Rust)

- `cargo fmt --check` doit passer sans diff.
- `cargo clippy -- -D warnings` doit passer sans erreur.
- `cargo build --release` ne doit produire **aucun warning**.
- Une fonction fait au maximum **25 lignes**, accolades non comprises.
- Maximum **5 fonctions** par fichier `main.rs` (hors `mod tests`).
- Noms en `snake_case` pour les fonctions et variables, `PascalCase` pour les types.
- Pas de ligne de plus de **100 colonnes**.

### Interdits globaux

- **Aucune crate externe.** Uniquement la bibliothèque standard, sauf mention explicite dans le sujet.
- `unsafe` est interdit sauf dans le jour dédié.
- `unwrap()`, `expect()` et `panic!()` sont interdits **à partir de Rust 02**, sauf mention contraire.
- Pas de `.clone()` "de confort" : si un exercice porte sur l'ownership, le clone est considéré comme un contournement et vaut 0.
- Pas de `std::process::exit()` sauf demande explicite.

### Tests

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

### Erreurs

Si le programme prend des arguments et que ceux-ci sont invalides, il affiche un message d'erreur sur `stderr` et retourne un code de sortie non nul. Sauf mention contraire, le format du message est libre.

---

# Rust 00 — Premiers pas, types, fonctions

**Objectifs du jour :** installer et manipuler la toolchain, comprendre les types scalaires, écrire des fonctions, découvrir le déplacement (move) sans encore le théoriser.

---

### Exercice 00 : ft_hello

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex00/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `println!`                  |

Écrivez un programme qui affiche exactement la chaîne suivante, suivie d'un retour à la ligne :

```
$> cargo run
Hello, Piscine!
$>
```

Le binaire produit doit s'appeler `ft_hello`.

---

### Exercice 01 : ft_countdown

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex01/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `println!`, `print!`        |

Écrivez une fonction qui affiche les nombres de `n` jusqu'à `0` inclus, séparés par un espace, puis un retour à la ligne.

```rust
fn ft_countdown(n: u32)
```

```
$> cargo run
10 9 8 7 6 5 4 3 2 1 0
$>
```

Si `n` vaut `0`, la fonction affiche `0` puis un retour à la ligne.

---

### Exercice 02 : ft_swap

|                       |                              |
| --------------------- | ---------------------------- |
| **Dossier de rendu**  | `ex02/`                      |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`  |
| **Autorisé**          | `println!`                   |
| **Interdit**          | `std::mem::swap`, `.clone()` |

Écrivez une fonction qui échange le contenu de deux entiers.

```rust
fn ft_swap(a: &mut i32, b: &mut i32)
```

Votre `main` doit démontrer le fonctionnement en affichant les valeurs avant et après l'appel.

> **Note :** vous aurez besoin d'une variable temporaire. Réfléchissez à pourquoi Rust vous empêche d'écrire `*a = *b; *b = *a;`.

---

### Exercice 03 : ft_fizzbuzz

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex03/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `println!`                  |

Écrivez un programme qui affiche les nombres de 1 à 100, un par ligne, avec les règles suivantes :

- multiple de 3 **et** de 5 → `fizzbuzz`
- multiple de 3 → `fizz`
- multiple de 5 → `buzz`
- le chiffre 3 apparaît dans le nombre → `fizz`
- le chiffre 5 apparaît dans le nombre → `buzz`
- sinon → le nombre

Les règles sont évaluées dans cet ordre : la première qui s'applique gagne.

```
$> cargo run | head -6
1
2
fizz
4
buzz
fizz
$>
```

---

### Exercice 04 : ft_is_prime

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex04/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `println!`, `u64::pow`      |

Écrivez une fonction qui détermine si un nombre est premier.

```rust
fn ft_is_prime(n: u64) -> bool
```

`0` et `1` ne sont pas premiers. Votre implémentation doit tourner en `O(√n)`. Une implémentation en `O(n)` vaut 0.

Votre `main` doit afficher tous les nombres premiers inférieurs à 100.

---

### Exercice 05 : ft_collatz

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex05/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `println!`                  |
| **Interdit**          | `while`, `for`, `loop`      |

Écrivez une fonction **récursive** qui retourne le nombre d'étapes de la suite de Collatz nécessaires pour atteindre 1.

```rust
fn ft_collatz(n: u64) -> u32
```

Règle : si `n` est pair, `n / 2` ; sinon `3 * n + 1`. `ft_collatz(1)` retourne `0`.

```
$> cargo run
ft_collatz(27) = 111
$>
```

---

### Exercice 06 : ft_reverse

|                       |                                         |
| --------------------- | --------------------------------------- |
| **Dossier de rendu**  | `ex06/`                                 |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`             |
| **Autorisé**          | `String`, `chars()`, `push`, `println!` |
| **Interdit**          | `.rev()`                                |

Écrivez une fonction qui retourne une nouvelle `String` contenant les caractères de l'entrée dans l'ordre inverse.

```rust
fn ft_reverse(s: &str) -> String
```

```
$> cargo run
"Bonjour" -> "ruojnoB"
"école"   -> "elocé"
$>
```

> **Attention :** votre fonction doit gérer correctement l'UTF-8. Inverser les octets d'une chaîne contenant des accents produit une chaîne invalide.

---

### Exercice 07 : ft_ownership

|                       |                                                      |
| --------------------- | ---------------------------------------------------- |
| **Dossier de rendu**  | `ex07/`                                              |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                          |
| **Autorisé**          | `String`, `println!`, `len()`                        |
| **Interdit**          | `.clone()`, `&` (aucune référence dans cet exercice) |

Écrivez deux fonctions :

```rust
fn ft_consume(s: String) -> usize
fn ft_give_back(s: String) -> (String, usize)
```

`ft_consume` prend possession de la chaîne et retourne sa longueur. `ft_give_back` fait la même chose mais **rend** la chaîne à l'appelant.

Dans votre `main`, démontrez que :

1. Après `ft_consume`, la variable d'origine n'est plus utilisable.
2. Après `ft_give_back`, on peut continuer à utiliser la chaîne retournée.

Ajoutez en commentaire, en haut du fichier, l'erreur exacte du compilateur que vous obtenez si vous tentez d'utiliser la chaîne après `ft_consume`.

---

# Rust 01 — Ownership, emprunts et slices

**Objectifs du jour :** maîtriser `&T` et `&mut T`, comprendre les règles d'aliasing, manipuler des slices, introduire les lifetimes explicites.

---

### Exercice 00 : ft_count_words

|                       |                                          |
| --------------------- | ---------------------------------------- |
| **Dossier de rendu**  | `ex00/`                                  |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`              |
| **Autorisé**          | `chars()`, `is_whitespace()`, `println!` |
| **Interdit**          | `split_whitespace()`, `split()`          |

Écrivez une fonction qui compte le nombre de mots d'une chaîne. Un mot est une suite de caractères non blancs.

```rust
fn ft_count_words(s: &str) -> usize
```

```
$> cargo run
"  bonjour   le   monde " -> 3
""                        -> 0
"     "                   -> 0
$>
```

---

### Exercice 01 : ft_split

|                       |                                                                                                           |
| --------------------- | --------------------------------------------------------------------------------------------------------- |
| **Dossier de rendu**  | `ex01/`                                                                                                   |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                                                                               |
| **Autorisé**          | `Vec`, `push`, `char_indices()`                                                                           |
| **Interdit**          | `split()`, `split_whitespace()`, `String` (la valeur de retour ne doit rien allouer d'autre que le `Vec`) |

Écrivez une fonction qui découpe une chaîne en mots et retourne un vecteur de **slices** pointant dans la chaîne d'origine.

```rust
fn ft_split(s: &str) -> Vec<&str>
```

Notez que la signature ci-dessus compile grâce à l'élision de lifetime. Écrivez en commentaire la signature équivalente avec le lifetime explicite.

```
$> cargo run
["bonjour", "le", "monde"]
$>
```

---

### Exercice 02 : ft_longest

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex02/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `len()`, `println!`         |

Écrivez une fonction qui retourne la plus longue des deux chaînes passées en paramètre.

```rust
fn ft_longest<'a>(a: &'a str, b: &'a str) -> &'a str
```

En cas d'égalité, retournez la première.

Dans votre `main`, écrivez **en commentaire** un exemple de code qui ne compile pas à cause du lifetime, avec l'erreur du compilateur associée.

---

### Exercice 03 : ft_strjoin

|                       |                                       |
| --------------------- | ------------------------------------- |
| **Dossier de rendu**  | `ex03/`                               |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`           |
| **Autorisé**          | `String`, `push_str`, `with_capacity` |
| **Interdit**          | `join()`, `concat()`, `format!`       |

Écrivez une fonction qui concatène toutes les chaînes d'un slice en les séparant par un délimiteur.

```rust
fn ft_strjoin(strs: &[&str], sep: &str) -> String
```

Votre implémentation doit faire **une seule allocation**. Utilisez `String::with_capacity` après avoir calculé la taille finale.

```
$> cargo run
ft_strjoin(&["a", "b", "c"], "-") -> "a-b-c"
ft_strjoin(&[], "-")              -> ""
ft_strjoin(&["seul"], "-")        -> "seul"
$>
```

---

### Exercice 04 : ft_bubble_sort

|                       |                                         |
| --------------------- | --------------------------------------- |
| **Dossier de rendu**  | `ex04/`                                 |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`             |
| **Autorisé**          | `len()`, `swap()`, indexation           |
| **Interdit**          | `sort()`, `sort_by()`, toute allocation |

Écrivez une fonction qui trie un slice d'entiers en place, par ordre croissant.

```rust
fn ft_bubble_sort(arr: &mut [i32])
```

Le tri doit être **en place** : aucun `Vec` ni `String` ne doit être créé.

---

### Exercice 05 : ft_rotate

|                       |                                                     |
| --------------------- | --------------------------------------------------- |
| **Dossier de rendu**  | `ex05/`                                             |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                         |
| **Autorisé**          | `len()`, `swap()`, `reverse()`                      |
| **Interdit**          | `rotate_left()`, `rotate_right()`, toute allocation |

Écrivez une fonction qui décale les éléments d'un slice de `n` positions vers la gauche, en place.

```rust
fn ft_rotate(arr: &mut [i32], n: usize)
```

`n` peut être supérieur à la longueur du slice.

```
$> cargo run
[1, 2, 3, 4, 5] rotate 2 -> [3, 4, 5, 1, 2]
[1, 2, 3] rotate 7       -> [2, 3, 1]
$>
```

> **Indice :** l'algorithme des trois renversements fait ça en `O(n)` sans allocation.

---

### Exercice 06 : ft_borrow_checker

|                       |                                           |
| --------------------- | ----------------------------------------- |
| **Dossier de rendu**  | `ex06/`                                   |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`, `answers.md` |
| **Autorisé**          | tout                                      |

On vous donne cinq extraits de code qui ne compilent pas. Pour chacun :

1. Reproduisez-le dans une fonction `case_0` à `case_4` de votre `main.rs`, **corrigé** pour qu'il compile.
2. Dans `answers.md`, indiquez le code d'erreur (`E0499`, `E0502`, etc.), expliquez en deux phrases la règle violée, et justifiez votre correction.

```rust
// case_0
let mut v = vec![1, 2, 3];
let first = &v[0];
v.push(4);
println!("{}", first);

// case_1
let mut s = String::from("hello");
let r1 = &mut s;
let r2 = &mut s;
println!("{} {}", r1, r2);

// case_2
fn dangle() -> &String {
    let s = String::from("hello");
    &s
}

// case_3
let v = vec![1, 2, 3];
for i in &v {
    v.push(*i);
}

// case_4
let s = String::from("hello");
let r = &s;
drop(s);
println!("{}", r);
```

---

# Rust 02 — Structs, enums et pattern matching

**Objectifs du jour :** modéliser des données avec `struct` et `enum`, exploiter `match` de façon exhaustive, découvrir `Option` et `Result`.

> À partir d'ici, `unwrap()`, `expect()` et `panic!()` sont **interdits**, et les tests unitaires sont **obligatoires**.

---

### Exercice 00 : ft_point

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex00/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `f64::sqrt`, `f64::powi`    |

Définissez une structure `Point` avec deux champs `x` et `y` de type `f64`, puis implémentez :

```rust
impl Point {
    fn new(x: f64, y: f64) -> Self
    fn origin() -> Self
    fn distance(&self, other: &Point) -> f64
    fn translate(&mut self, dx: f64, dy: f64)
}
```

`new` et `origin` sont des fonctions associées, les deux autres des méthodes. Expliquez la différence en commentaire.

---

### Exercice 01 : ft_shapes

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex01/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `std::f64::consts::PI`      |
| **Interdit**          | `_ =>` dans les `match`     |

Définissez l'énumération suivante :

```rust
enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { a: f64, b: f64, c: f64 },
}
```

Implémentez `area(&self) -> f64` et `perimeter(&self) -> f64` en utilisant `match`.

Le bras `_ =>` est interdit : vos `match` doivent être exhaustifs par énumération explicite. Ajoutez ensuite une variante `Square { side: f64 }` et constatez ce que le compilateur vous dit.

---

### Exercice 02 : ft_safe_div

|                       |                                        |
| --------------------- | -------------------------------------- |
| **Dossier de rendu**  | `ex02/`                                |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`            |
| **Autorisé**          | `Option`, `checked_div`, `checked_rem` |

Écrivez les fonctions suivantes, qui retournent `None` en cas de division par zéro ou de débordement :

```rust
fn ft_safe_div(a: i32, b: i32) -> Option<i32>
fn ft_safe_mod(a: i32, b: i32) -> Option<i32>
fn ft_div_mod(a: i32, b: i32) -> Option<(i32, i32)>
```

`ft_div_mod` doit être écrite en réutilisant les deux premières, avec l'opérateur `?`.

> **Piège :** `i32::MIN / -1` déborde. Votre fonction doit retourner `None`, pas paniquer.

---

### Exercice 03 : ft_parse_args

|                       |                                                    |
| --------------------- | -------------------------------------------------- |
| **Dossier de rendu**  | `ex03/`                                            |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                        |
| **Autorisé**          | `std::env::args`, `parse()`, `Result`, `eprintln!` |

Écrivez un programme qui prend deux entiers en arguments et affiche leur somme.

```rust
fn ft_parse_args(args: &[String]) -> Result<(i32, i32), String>
```

Gestion d'erreur attendue :

```
$> cargo run -- 21 21
42
$> cargo run -- 21
Error: expected 2 arguments, got 1
$> echo $?
1
$> cargo run -- 21 abc
Error: 'abc' is not a valid integer
$>
```

Le message d'erreur va sur `stderr`. Le code de retour est `1` en cas d'erreur.

---

### Exercice 04 : ft_traffic_light

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex04/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `match`, `#[derive(...)]`   |

Modélisez un feu tricolore comme une machine à états :

```rust
enum Light {
    Red,
    Green,
    Yellow,
}

impl Light {
    fn next(self) -> Light
    fn duration(&self) -> u32
}
```

Durées : rouge 60s, vert 45s, jaune 5s. Cycle : rouge → vert → jaune → rouge.

Notez que `next` prend `self` par valeur et non `&self`. Expliquez en commentaire pourquoi c'est un choix pertinent ici.

Votre `main` doit afficher 10 transitions successives avec le temps cumulé.

---

### Exercice 05 : ft_matcher

|                       |                               |
| --------------------- | ----------------------------- | --- |
| **Dossier de rendu**  | `ex05/`                       |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`   |
| **Autorisé**          | `match`, gardes, `@`, `..`, ` | `   |
| **Interdit**          | `if`, `else`                  |

Écrivez une fonction qui classifie un tuple selon les règles suivantes, en un **seul `match`** et **sans aucun `if`** :

```rust
fn ft_classify(input: (i32, i32, &str)) -> String
```

| Condition                                         | Retour                 |
| ------------------------------------------------- | ---------------------- |
| Les deux entiers valent 0                         | `"origin"`             |
| Le premier vaut 0                                 | `"on y axis"`          |
| Le second vaut 0                                  | `"on x axis"`          |
| Les deux entiers sont égaux et la chaîne est vide | `"diagonal, unnamed"`  |
| Les deux entiers sont égaux                       | `"diagonal: <chaîne>"` |
| Le premier est entre 1 et 9 inclus                | `"small x: <valeur>"`  |
| Autre                                             | `"generic"`            |

Utilisez les gardes (`if` dans un bras de `match` est autorisé, contrairement au `if` classique), les liaisons `@` et le motif `|`.

---

### Exercice 06 : ft_expr

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex06/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `Box`, `match`, `Option`    |

Définissez un arbre d'expression arithmétique :

```rust
enum Expr {
    Num(f64),
    Add(Box<Expr>, Box<Expr>),
    Sub(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
    Div(Box<Expr>, Box<Expr>),
}
```

Implémentez :

```rust
fn eval(&self) -> Option<f64>
fn to_string(&self) -> String
```

`eval` retourne `None` en cas de division par zéro, y compris si l'erreur survient dans un sous-arbre. `to_string` produit une forme entièrement parenthésée.

```
$> cargo run
((3 + 4) * 2) = 14
(1 / 0) = undefined
$>
```

Expliquez en commentaire pourquoi `Box` est nécessaire ici et ce que dit le compilateur si vous l'enlevez.

---

# Rust 03 — Traits et génériques

**Objectifs du jour :** définir et implémenter des traits, écrire du code générique avec des bornes, comprendre la distinction entre monomorphisation et dispatch dynamique.

---

### Exercice 00 : ft_describable

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex00/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `trait`, `impl`, `format!`  |

Définissez un trait :

```rust
trait Describable {
    fn name(&self) -> String;
    fn describe(&self) -> String {
        format!("This is a {}", self.name())
    }
}
```

Implémentez-le pour trois types de votre choix, dont au moins une struct et une enum. Pour un des trois, redéfinissez la méthode par défaut `describe`.

---

### Exercice 01 : ft_max_generic

|                       |                                                |
| --------------------- | ---------------------------------------------- |
| **Dossier de rendu**  | `ex01/`                                        |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                    |
| **Autorisé**          | `PartialOrd`, `Option`                         |
| **Interdit**          | `iter().max()`, `.clone()`, `Copy` comme borne |

Écrivez une fonction générique qui retourne une référence vers le plus grand élément d'un slice.

```rust
fn ft_max<T: PartialOrd>(slice: &[T]) -> Option<&T>
```

Retourne `None` si le slice est vide. Votre fonction doit fonctionner avec `i32`, `f64`, `String` et `&str` sans modification.

Écrivez ensuite la variante avec la syntaxe `where` et expliquez en commentaire pourquoi `PartialOrd` suffit et pourquoi `Ord` serait trop restrictif.

---

### Exercice 02 : ft_display

|                       |                                   |
| --------------------- | --------------------------------- |
| **Dossier de rendu**  | `ex02/`                           |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`       |
| **Autorisé**          | `std::fmt`, `std::str::FromStr`   |
| **Interdit**          | `#[derive(Debug)]` sur `Duration` |

Définissez une structure `Duration` stockant un nombre total de secondes, puis implémentez :

- `std::fmt::Display` → format `2h 15m 03s` (les composantes nulles de tête sont omises, `0s` si la durée est nulle)
- `std::fmt::Debug` manuellement → format `Duration(8103)`
- `std::str::FromStr` → parse `"2h 15m 03s"` et retourne `Err` sur entrée invalide

```
$> cargo run
"2h 15m 03s".parse::<Duration>() -> Duration(8103)
"90m".parse::<Duration>()        -> Duration(5400)
"bonjour".parse::<Duration>()    -> Err(ParseDurationError)
$>
```

---

### Exercice 03 : ft_vector2

|                       |                                                        |
| --------------------- | ------------------------------------------------------ |
| **Dossier de rendu**  | `ex03/`                                                |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                            |
| **Autorisé**          | `std::ops`, `#[derive(Clone, Copy, PartialEq, Debug)]` |

Définissez `Vector2 { x: f64, y: f64 }` et implémentez la surcharge des opérateurs suivants :

- `Add`, `Sub` entre deux `Vector2`
- `Mul<f64>` (produit par un scalaire)
- `Neg`
- `AddAssign`
- `Index<usize>` (`v[0]` → x, `v[1]` → y)

Ajoutez les méthodes `dot`, `length` et `normalize`. `normalize` retourne `Option<Vector2>` et vaut `None` pour le vecteur nul.

**Bonus :** implémentez aussi `Mul<Vector2> for f64` pour que `2.0 * v` fonctionne.

---

### Exercice 04 : ft_dyn_shapes

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex04/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `Box`, `dyn`, `Vec`         |

Reprenez le trait `Shape` avec les méthodes `area` et `name`. Implémentez-le pour `Circle`, `Rectangle` et `Triangle` (trois structs distinctes cette fois, pas une enum).

Écrivez ensuite :

```rust
fn total_area(shapes: &[Box<dyn Shape>]) -> f64
fn largest(shapes: &[Box<dyn Shape>]) -> Option<&dyn Shape>
```

Dans `answers.md`, comparez cette approche avec l'enum de Rust 02 ex01 : coût à l'exécution, extensibilité, exhaustivité du `match`. Indiquez dans quel cas vous choisiriez l'une plutôt que l'autre.

---

### Exercice 05 : ft_stack

|                       |                            |
| --------------------- | -------------------------- |
| **Dossier de rendu**  | `ex05/`                    |
| **Fichiers à rendre** | `Cargo.toml`, `src/lib.rs` |
| **Autorisé**          | `Vec`, `Option`            |

Implémentez une pile générique :

```rust
pub struct Stack<T> { /* ... */ }

impl<T> Stack<T> {
    pub fn new() -> Self
    pub fn push(&mut self, item: T)
    pub fn pop(&mut self) -> Option<T>
    pub fn peek(&self) -> Option<&T>
    pub fn len(&self) -> usize
    pub fn is_empty(&self) -> bool
}
```

Implémentez également `Default`, et `Display` **uniquement** quand `T: Display` (implémentation conditionnelle).

Clippy vous dira quelque chose sur `len` et `new` : lisez le lint et corrigez.

---

### Exercice 06 : ft_supertrait

|                       |                                     |
| --------------------- | ----------------------------------- |
| **Dossier de rendu**  | `ex06/`                             |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`         |
| **Autorisé**          | `trait`, `dyn`, `std::fmt::Display` |

Définissez une hiérarchie de traits :

```rust
trait Animal {
    fn name(&self) -> String;
    fn sound(&self) -> String;
}

trait Pet: Animal + std::fmt::Display {
    fn owner(&self) -> String;
    fn greet(&self) -> String {
        format!("{} says {} to {}", self.name(), self.sound(), self.owner())
    }
}
```

Implémentez `Pet` pour deux types. Écrivez une fonction générique `fn introduce<P: Pet>(pet: &P)` et une fonction dynamique `fn introduce_dyn(pet: &dyn Pet)`.

Tentez ensuite d'ajouter une méthode générique `fn play<T>(&self, toy: T)` au trait `Pet` et d'utiliser `&dyn Pet`. Notez l'erreur obtenue et expliquez la notion de trait _object-safe_ dans `answers.md`.

---

# Rust 04 — Collections et itérateurs

**Objectifs du jour :** manipuler `Vec`, `HashMap`, `HashSet`, `VecDeque`, et surtout penser en itérateurs plutôt qu'en boucles.

---

### Exercice 00 : ft_vec_ops

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex00/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `Vec` et ses méthodes       |

Implémentez les fonctions suivantes, sans allouer de vecteur intermédiaire :

```rust
fn ft_dedup_sorted(v: &mut Vec<i32>)      // supprime les doublons consécutifs
fn ft_partition_evens(v: &mut Vec<i32>) -> usize  // pairs devant, retourne l'index de séparation
fn ft_chunks_sum(v: &[i32], size: usize) -> Vec<i32>
```

`ft_partition_evens` doit être stable en **aucune** garantie d'ordre mais s'exécuter en `O(n)` et en place.

---

### Exercice 01 : ft_word_count

|                       |                                  |
| --------------------- | -------------------------------- |
| **Dossier de rendu**  | `ex01/`                          |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`      |
| **Autorisé**          | `HashMap`, `BTreeMap`, `entry()` |

Écrivez une fonction qui compte les occurrences de chaque mot d'un texte, insensible à la casse.

```rust
fn ft_word_count(text: &str) -> HashMap<String, usize>
```

Votre `main` lit `stdin` et affiche les mots triés par fréquence décroissante, puis par ordre alphabétique en cas d'égalité.

```
$> echo "le chat le chien LE chat" | cargo run
3 le
2 chat
1 chien
$>
```

Utilisez l'API `entry` : une solution avec `contains_key` puis `get` vaut la moitié des points.

---

### Exercice 02 : ft_no_loops

|                       |                                |
| --------------------- | ------------------------------ |
| **Dossier de rendu**  | `ex02/`                        |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`    |
| **Autorisé**          | chaînes d'itérateurs, closures |
| **Interdit**          | `for`, `while`, `loop`, `mut`  |

Implémentez chacune des fonctions suivantes en **une seule expression**, sans boucle et sans variable mutable :

```rust
fn ft_sum_of_squares(v: &[i32]) -> i32
fn ft_evens_doubled(v: &[i32]) -> Vec<i32>
fn ft_longest_word(text: &str) -> Option<&str>
fn ft_all_positive(v: &[i32]) -> bool
fn ft_index_of(v: &[i32], target: i32) -> Option<usize>
fn ft_flatten(v: &[Vec<i32>]) -> Vec<i32>
fn ft_zip_sum(a: &[i32], b: &[i32]) -> Vec<i32>
fn ft_running_total(v: &[i32]) -> Vec<i32>
```

Chaque corps de fonction tient sur une seule expression, éventuellement multi-lignes.

---

### Exercice 03 : ft_fibonacci

|                       |                             |
| --------------------- | --------------------------- |
| **Dossier de rendu**  | `ex03/`                     |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs` |
| **Autorisé**          | `Iterator`, `checked_add`   |

Créez une structure `Fibonacci` qui implémente le trait `Iterator` avec `Item = u64`.

L'itérateur s'arrête (retourne `None`) lorsque la valeur suivante déborderait `u64`.

```rust
let fibs: Vec<u64> = Fibonacci::new().take(10).collect();
// [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]

let count = Fibonacci::new().count();
// 94
```

Votre `main` doit démontrer l'usage de `take`, `filter`, `skip_while` et `sum` sur votre itérateur.

---

### Exercice 04 : ft_matrix

|                       |                                            |
| --------------------- | ------------------------------------------ |
| **Dossier de rendu**  | `ex04/`                                    |
| **Fichiers à rendre** | `Cargo.toml`, `src/lib.rs`                 |
| **Autorisé**          | `Vec`, `Index`, `IndexMut`, `IntoIterator` |

Implémentez une matrice générique stockée en un seul `Vec<T>` (row-major) :

```rust
pub struct Matrix<T> {
    data: Vec<T>,
    rows: usize,
    cols: usize,
}
```

Méthodes attendues : `new` (avec `T: Default + Clone`), `get`/`get_mut` retournant des `Option`, `Index<(usize, usize)>`, `IndexMut<(usize, usize)>`, `transpose`, et `rows_iter()` retournant un itérateur sur les lignes sous forme de slices.

Implémentez `IntoIterator` pour `Matrix<T>`, `&Matrix<T>` et `&mut Matrix<T>`.

---

### Exercice 05 : ft_anagrams

|                       |                                                |
| --------------------- | ---------------------------------------------- |
| **Dossier de rendu**  | `ex05/`                                        |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`                    |
| **Autorisé**          | `HashMap`, `HashSet`, `sort_unstable`, `entry` |

Écrivez une fonction qui regroupe les anagrammes d'une liste de mots.

```rust
fn ft_group_anagrams(words: &[&str]) -> Vec<Vec<String>>
```

Les groupes sont triés par taille décroissante, et les mots à l'intérieur d'un groupe par ordre alphabétique. La comparaison est insensible à la casse et aux accents ne sont **pas** normalisés.

```
$> cargo run
["chien", "niche", "chine"]
["arbre"]
$>
```

---

### Exercice 06 : ft_lru

|                       |                            |
| --------------------- | -------------------------- |
| **Dossier de rendu**  | `ex06/`                    |
| **Fichiers à rendre** | `Cargo.toml`, `src/lib.rs` |
| **Autorisé**          | `HashMap`, `VecDeque`      |

Implémentez un cache LRU (Least Recently Used) de capacité fixe :

```rust
pub struct LruCache<K, V> { /* ... */ }

impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
    pub fn new(capacity: usize) -> Self
    pub fn get(&mut self, key: &K) -> Option<&V>
    pub fn put(&mut self, key: K, value: V) -> Option<V>
    pub fn len(&self) -> usize
}
```

`get` compte comme un accès et rafraîchit la position de la clé. `put` sur un cache plein évince l'entrée la moins récemment utilisée et la retourne.

Une implémentation avec `get` en `O(n)` est acceptée pour ce jour, mais documentez en commentaire ce qu'il faudrait pour atteindre `O(1)`.

---

# Rust 05 — Erreurs, modules et tests

**Objectifs du jour :** structurer un crate en modules, concevoir un type d'erreur propre, écrire des tests unitaires et d'intégration.

---

### Exercice 00 : ft_modules

|                       |                                                                                                            |
| --------------------- | ---------------------------------------------------------------------------------------------------------- |
| **Dossier de rendu**  | `ex00/`                                                                                                    |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`, `src/math/mod.rs`, `src/math/geometry.rs`, `src/math/stats.rs`, `src/text.rs` |
| **Autorisé**          | `mod`, `pub`, `use`, `pub(crate)`                                                                          |

Réorganisez du code existant en modules :

- `math::geometry` : `area_circle`, `area_rectangle`, une constante privée
- `math::stats` : `mean`, `median`, `stddev` (tous retournant `Option<f64>`)
- `text` : `capitalize`, `slugify`

Exigences :

- `math::stats::median` doit appeler une fonction privée de tri définie dans le même module.
- `math::geometry` doit exposer une fonction utilisée par `math::stats`, avec une visibilité `pub(crate)` et non `pub`.
- Le `main.rs` importe tout via `use` en tête de fichier, jamais avec des chemins complets dans le corps.

---

### Exercice 01 : ft_error_type

|                       |                                                   |
| --------------------- | ------------------------------------------------- |
| **Dossier de rendu**  | `ex01/`                                           |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`, `src/error.rs`       |
| **Autorisé**          | `std::error::Error`, `std::fmt`, `From`           |
| **Interdit**          | toute crate externe (`thiserror`, `anyhow`, etc.) |

Définissez un type d'erreur maison :

```rust
#[derive(Debug)]
pub enum ConfigError {
    Io(std::io::Error),
    Parse { line: usize, message: String },
    MissingKey(String),
}
```

Implémentez :

- `std::fmt::Display` avec des messages lisibles
- `std::error::Error` avec `source()` correctement renseigné pour la variante `Io`
- `From<std::io::Error> for ConfigError`

Écrivez ensuite une fonction `fn load_config(path: &str) -> Result<HashMap<String, String>, ConfigError>` qui parse un fichier `clé=valeur`, ignore les lignes vides et les commentaires (`#`), et exploite l'opérateur `?` sans conversion manuelle.

---

### Exercice 02 : ft_question_mark

|                       |                                           |
| --------------------- | ----------------------------------------- |
| **Dossier de rendu**  | `ex02/`                                   |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`               |
| **Autorisé**          | `Result`, `Option`, `?`, `Box<dyn Error>` |
| **Interdit**          | `match` sur un `Result`                   |

Réécrivez la chaîne de traitement suivante sans aucun `match` ni `if let`, uniquement avec `?` et les combinateurs (`map`, `and_then`, `ok_or`, `map_err`, `unwrap_or_default`) :

```rust
fn read_number_from_file(path: &str) -> Result<i64, Box<dyn Error>>
fn first_even_line(text: &str) -> Option<&str>
fn sum_all_numbers(text: &str) -> Result<i64, ParseIntError>
```

Ajoutez une fonction qui collecte un `Vec<Result<T, E>>` en `Result<Vec<T>, E>` en utilisant `collect` — expliquez en commentaire pourquoi ça fonctionne.

---

### Exercice 03 : ft_tests

|                       |                                                       |
| --------------------- | ----------------------------------------------------- |
| **Dossier de rendu**  | `ex03/`                                               |
| **Fichiers à rendre** | `Cargo.toml`, `src/lib.rs`, `tests/integration.rs`    |
| **Autorisé**          | `#[test]`, `#[should_panic]`, `assert!`, `assert_eq!` |

On vous fournit une bibliothèque de manipulation de chaînes à implémenter : `truncate_words`, `is_palindrome`, `caesar_cipher`, `levenshtein`.

Exigences :

- Chaque fonction a au minimum 4 tests unitaires dans `src/lib.rs`, dont un cas vide et un cas UTF-8.
- `tests/integration.rs` teste les fonctions **uniquement** via l'API publique et combine au moins deux fonctions par test.
- Au moins un test utilise `#[should_panic(expected = "...")]`.
- Au moins un test est marqué `#[ignore]` avec une justification en commentaire.
- `cargo test` doit afficher tous les tests au vert.

---

### Exercice 04 : ft_ls

|                       |                                    |
| --------------------- | ---------------------------------- |
| **Dossier de rendu**  | `ex04/`                            |
| **Fichiers à rendre** | `Cargo.toml`, `src/main.rs`        |
| **Autorisé**          | `std::fs`, `std::path`, `std::env` |

Écrivez une version simplifiée de `ls` :

```
$> cargo run -- -l /tmp
```

Options à gérer : `-a` (fichiers cachés), `-l` (format long : taille, date de modification, nom), `-r` (ordre inverse), `-R` (récursif).

Aucune erreur ne doit faire paniquer le programme : un dossier illisible produit un message sur `stderr` et le programme continue avec les autres entrées, à la manière du vrai `ls`. Le code de retour est `2` si au moins une erreur est survenue.

---

# Rust 06 — Pointeurs intelligents et intérieur mutable

**Objectifs du jour :** `Box`, `Rc`, `RefCell`, `Weak`, `Deref`, `Drop`, et les structures de données auto-référentielles.

- **ex00 : ft_boxed_list** — liste chaînée simplement chaînée avec `Option<Box<Node<T>>>`, avec `push_front`, `pop_front`, `len`, `Iterator`, et un `Drop` **itératif** (une implémentation récursive fait déborder la pile sur 100 000 éléments : démontrez-le puis corrigez).
- **ex01 : ft_my_box** — implémentez `MyBox<T>` avec `Deref` et `DerefMut`, et démontrez la coercition de déréférencement.
- **ex02 : ft_rc_tree** — arbre où chaque nœud connaît ses enfants (`Rc<RefCell<Node>>`) et son parent (`Weak`). Expliquez la fuite mémoire obtenue si on utilise `Rc` des deux côtés.
- **ex03 : ft_observer** — pattern observateur avec `Rc<RefCell<...>>` et `Weak`, plus une démonstration de `already_borrowed` (panique `RefCell` à l'exécution) et sa correction.
- **ex04 : ft_drop_order** — instrumentez `Drop` sur plusieurs types imbriqués et documentez l'ordre exact de destruction observé.

---

# Rust 07 — Concurrence

**Objectifs du jour :** threads, `Send`/`Sync`, canaux, `Arc<Mutex<T>>`, scoped threads.

- **ex00 : ft_spawn** — lancez N threads qui calculent chacun une portion d'une somme, joignez-les et agrégez.
- **ex01 : ft_channel** — pipeline producteur/consommateur avec `mpsc`, arrêt propre par fermeture du canal.
- **ex02 : ft_shared_counter** — compteur partagé avec `Arc<Mutex<T>>`, puis version `AtomicUsize`. Comparez les temps d'exécution.
- **ex03 : ft_thread_pool** — pool de threads avec file de tâches (`Arc<Mutex<Receiver>>`), méthode `execute`, arrêt propre dans `Drop`.
- **ex04 : ft_scoped** — parallélisez un traitement sur un slice emprunté avec `std::thread::scope`, sans `Arc` ni `clone`.
- **ex05 : ft_deadlock** — écrivez volontairement un interblocage à deux mutex, prouvez-le, puis corrigez par ordonnancement des verrous. Documentez dans `answers.md`.

---

# Rust 08 — Unsafe, FFI et macros

**Objectifs du jour :** sortir du modèle sûr en connaissance de cause, s'interfacer avec du C, écrire des macros déclaratives.

- **ex00 : ft_raw_pointers** — manipulez `*const T` / `*mut T`, réimplémentez `split_at_mut` avec `unsafe`. Chaque bloc `unsafe` porte un commentaire `// SAFETY:` justifiant les invariants.
- **ex01 : ft_my_vec** — `MyVec<T>` avec allocation manuelle (`std::alloc`), `push`, `pop`, `Drop`, gestion de la croissance.
- **ex02 : ft_ffi_call** — appelez `strlen`, `abs` et `getpid` de la libc via `extern "C"`, avec des wrappers sûrs.
- **ex03 : ft_ffi_export** — exposez une fonction Rust en `#[no_mangle] extern "C"`, compilez en `cdylib`, appelez-la depuis un petit programme C fourni avec un `build.rs`.
- **ex04 : ft_macro_rules** — écrivez `ft_vec!`, `ft_hashmap!`, et une macro `ft_assert_close!` acceptant un epsilon optionnel. Gérez les répétitions `$(...),*` et la virgule finale.

---

# Rush 00 — Weekend

Projet en binôme, à rendre le dimanche à 23h42. Choisissez **un** des trois sujets.

### Sujet A — `ft_shell`

Un shell interactif minimal : prompt, parsing de la ligne de commande, exécution via `std::process::Command`, gestion de `cd` et `exit` en builtins, redirections `>` et `<`, pipes `|` entre deux commandes, gestion de `Ctrl-C` sans quitter le shell.

### Sujet B — `ft_raytracer`

Un lanceur de rayons produisant une image PPM : sphères et plans, matériaux diffus et métalliques, éclairage ponctuel, ombres portées, antialiasing par supersampling, scène décrite dans un fichier de configuration parsé maison. Bonus : parallélisation par lignes avec `std::thread::scope`.

### Sujet C — `ft_json`

Un parseur et sérialiseur JSON complet : lexer, parser récursif descendant, enum `Value` couvrant les six types JSON, gestion des échappements et de l'Unicode, messages d'erreur indiquant ligne et colonne, sérialisation compacte et indentée. Aucune crate externe.

**Exigences communes au rush :**

- `cargo clippy -- -D warnings` propre
- couverture de tests raisonnable, `cargo test` au vert
- un `README.md` expliquant l'architecture et la répartition du travail
- aucune crate externe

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
