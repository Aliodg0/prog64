# PROG64 – Linear Genetic Programming sur CartPole

Projet en Rust réalisé à l'INSA Rennes, dans le cadre du module Qualité Logicielle.

Le but : faire évoluer automatiquement de petits programmes (LGP) jusqu'à en trouver un qui arrive à tenir le pendule en équilibre sur le chariot de CartPole.

## Organisation

Il y a deux crates :

- `env` : l'environnement CartPole et le générateur pseudo-aléatoire PCG
- `prog64` (dans le dossier `lgp/`) : les programmes, leur encodage, l'interpréteur, l'évaluation et l'évolution

```text
prog64/
├── Cargo.toml
├── Cargo.lock
├── .gitignore
├── env/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── cartpole.rs
│       └── pcgrng.rs
└── lgp/
    ├── Cargo.toml
    ├── src/
    │   ├── lib.rs
    │   ├── main.rs
    │   ├── instruction.rs
    │   ├── program.rs
    │   ├── interpreter.rs
    │   ├── evaluation.rs
    │   └── evolution.rs
    └── tests/
        └── integration_cartpole.rs
```

## Les programmes

Un programme, c'est 5 instructions exécutées les unes après les autres. Chacune tient sur 11 bits :

| op | destination | opérande a | opérande b |
|---|---|---|---|
| 3 bits | 2 bits | 3 bits | 3 bits |

Pour un opérande, le premier bit indique si on lit une entrée ou un registre, les deux autres donnent son numéro. Au total 5 × 11 = 55 bits, donc un programme entier rentre dans un `u64`.

Les opérations sont `Add`, `Sub`, `Mul`, `Div`, `Ln`, `Exp`, `Max` et `Min`. Pour éviter les valeurs absurdes :

- `Div` renvoie 0 si le diviseur est (presque) nul
- `Ln` s'applique à la valeur absolue de `a`, avec un minimum pour ne pas faire ln(0)
- `Exp` limite `a` à l'intervalle [-10, 10]
- tout résultat est borné à ±1 000 000, et remplacé par 0 s'il n'est pas fini

`Ln` et `Exp` n'utilisent que `a`.

Il y a 4 entrées, qui correspondent à l'état du CartPole (position du chariot, vitesse du chariot, angle du pendule, vitesse angulaire), et 4 registres initialisés à 0. La sortie du programme est la valeur finale de `R0`.

## Contrôle du CartPole

À chaque pas, on exécute le programme sur l'état courant. Si le résultat est strictement positif, le chariot est poussé à droite, sinon à gauche.

On gagne 1 point par pas tant qu'on reste dans les limites, avec 500 pas maximum par épisode.

## L'algorithme évolutionnaire

On part d'une population de programmes tirés au hasard (seuls les 55 bits utiles sont gardés). Ensuite, à chaque génération :

1. chaque programme est évalué : son score est la moyenne sur plusieurs épisodes
2. on trie par score décroissant
3. les meilleurs survivent et sont recopiés tels quels (élitisme)
4. on complète la population avec des mutants : un parent est choisi au hasard parmi les survivants, et chaque bit de sa copie peut être inversé selon le taux de mutation

Il n'y a pas de croisement, seulement de la mutation. On garde de côté le meilleur programme vu sur l'ensemble des générations.

## Reproductibilité

Tout l'aléatoire passe par `PCGRng`, donc avec la même configuration et la même graine on obtient le même résultat.

Pendant l'évolution, tous les programmes sont évalués sur les mêmes épisodes (graines `seed`, `seed + 1`, etc.), ce qui permet de les comparer équitablement.

## Paramètres utilisés

Définis dans `main.rs` :

| Paramètre | Valeur |
|---|---:|
| Taille de la population | 120 |
| Nombre de générations | 40 |
| Taux de survie | 0,20 |
| Taux de mutation | 0,02 |
| Épisodes par évaluation | 100 |
| Graine d'évolution | 10099 |
| Épisodes de validation | 100 |
| Graine de validation | 1000 |

Ça fait 4 800 évaluations de 100 épisodes chacune. À la fin, le meilleur programme est retesté sur 100 nouveaux épisodes (graines 1000 à 1099), qui n'ont pas servi pendant l'évolution.

Le programme affiche le meilleur score et sa génération, le nombre d'évaluations, le programme (valeur `u64` puis ses 5 instructions), et les statistiques de validation : moyenne, min, max, écart-type et taux d'épisodes parfaits (500 pas).

## Compiler et lancer

Depuis la racine du dépôt :

```powershell
cargo build --workspace
cargo test --workspace
cargo run -p prog64 --release
```

Le `--release` est conseillé, l'évolution est assez longue.

Pour vérifier le formatage et passer Clippy :

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
```

## Tests

Les tests unitaires couvrent l'encodage et le décodage des instructions et des programmes, l'interpréteur et ses protections, l'évaluation, la reproductibilité de l'évolution et le rejet de paramètres invalides.

Les tests d'intégration (`tests/integration_cartpole.rs`) passent par l'API publique et vérifient en particulier que les statistiques d'évaluation sont reproductibles.


## Résultats de l'entraînement

Avec les paramètres présentés précédemment, le meilleur programme
a été obtenu à la 25e génération.

| Indicateur | Résultat |
|---|---|
| Meilleur score | 500 / 500 |
| Génération du meilleur programme | 25 |
| Nombre total d'évaluations | 4800 |
| Nombre d'épisodes de validation | 100 |
| Score moyen | 500 / 500 |
| Score minimum | 500 / 500 |
| Score maximum | 500 / 500 |
| Écart-type | 0.00 |
| Taux de réussite | 100 % |

Le meilleur programme a réussi à maintenir le pendule en équilibre
pendant 500 pas sur les 100 épisodes de validation, avec des graines
différentes de celles utilisées pendant l'entraînement.

## Analyse du meilleur programme

Le programme obtenu contient les cinq instructions suivantes :

```text
R0 = I2 + I3
R3 = max(R3, I3)
R1 = max(I2, I3)
R3 = R0 + I3
R0 = I2 + R0
```

Seules les instructions 1 et 5 influencent la valeur finale de R0.
On peut donc simplifier le programme :

```text
R0 = 2 * I2 + I3
```

Avec :
- I2 : angle du pendule
- I3 : vitesse angulaire du pendule

La stratégie obtenue ressemble à un correcteur proportionnel-dérivé
(PD). Le signe du résultat détermine la direction de la force
appliquée au chariot.

L'algorithme évolutionnaire a donc trouvé automatiquement une
stratégie de contrôle simple et efficace.
