use prog64::{
    evaluation,
    evolution::{self, EvolutionConfig},
    program,
};

fn main() {
    // paramètres de l'évolution
    let mut config = EvolutionConfig {
        population_size: 120,
        generations: 40,
        survival_rate: 0.20, // donc 24 survivants
        mutation_rate: 0.02,
        episodes: 100,
        seed: 10099,
    };
    // Lecture des paramètres de la ligne de commande
    let mut args = std::env::args().skip(1);

    while let Some(arg) = args.next() {
        let value = args.next().unwrap_or_else(|| {
            eprintln!("Valeur manquante pour {}", arg);
            std::process::exit(1);
        });

        match arg.as_str() {
            "--population" => {
                config.population_size = value.parse().expect("Taille de population invalide");
            }

            "--generations" => {
                config.generations = value.parse().expect("Nombre de générations invalide");
            }

            "--mutation" => {
                config.mutation_rate = value.parse().expect("Taux de mutation invalide");
            }

            "--survival" => {
                config.survival_rate = value.parse().expect("Taux de survie invalide");
            }

            "--episodes" => {
                config.episodes = value.parse().expect("Nombre d'épisodes invalide");
            }

            "--seed" => {
                config.seed = value.parse().expect("Graine invalide");
            }

            _ => {
                eprintln!("Paramètre inconnu : {}", arg);
                std::process::exit(1);
            }
        }
    }

    // pour la validation on prend d'autres seeds que pendant l'entraînement
    // (1000 à 1099, alors que l'évolution évalue sur 10099 et suivantes)
    let val_episodes = 100;
    let val_seed = 1000;

    println!("=== QLOG INSA RENNES - PROG64 (LGP CARTPOLE) ===");
    println!(
        "Pop: {} | Gen: {} | Survie: {:.0}% | Mut: {:.2}% | Episodes: {} | Seed: {}\n",
        config.population_size,
        config.generations,
        config.survival_rate * 100.0,
        config.mutation_rate * 100.0,
        config.episodes,
        config.seed
    );

    let res = evolution::run(config).unwrap_or_else(|e| {
        eprintln!("Erreur evolution : {:?}", e);
        std::process::exit(1);
    });

    println!("--- Resultats Evolution ---");
    // +1 parce que les générations sont comptées à partir de 0
    println!(
        "Meilleur score : {:.2} / 500 (gen {})",
        res.best_score,
        res.best_generation + 1
    );
    println!("Evaluations    : {}", res.evaluations);
    println!("Programme u64  : {}\n", res.best_program.bits());

    // affiche le programme instruction par instruction
    for i in 0..program::MAX_INSTRUCTIONS {
        if let Ok(instr) = res.best_program.instruction(i) {
            println!("  [{}] {:?}", i + 1, instr);
        }
    }

    println!(
        "\n--- Validation ({} episodes, seeds {}..{}) ---",
        val_episodes,
        val_seed,
        val_seed + val_episodes as u64 - 1
    );
    // Sauvegarde du meilleur programme
    res.best_program
        .save("best_program.txt")
        .expect("Erreur de sauvegarde");

    println!("Programme sauvegardé avec succès.");

    // Chargement du programme sauvegardé
    let loaded_program = program::Program::load("best_program.txt").expect("Erreur de chargement");

    println!("Programme chargé : {}", loaded_program.bits());

    // Vérification du programme chargé
    assert_eq!(res.best_program, loaded_program);
    let stats = evaluation::evaluate_statistics(&loaded_program, val_episodes, val_seed)
        .unwrap_or_else(|e| {
            eprintln!("Erreur validation : {:?}", e);
            std::process::exit(1);
        });

    // réussite = épisode où on atteint les 500 pas
    let success_rate = stats.perfect_episodes as f32 / stats.episodes as f32 * 100.0;
    println!(
        "Moyenne   : {:.2} / 500 (min: {:.2}, max: {:.2})",
        stats.mean_score, stats.min_score, stats.max_score
    );
    println!("Ecart-type: {:.2}", stats.standard_deviation);
    println!(
        "Reussite  : {}/{} ({:.2}%)",
        stats.perfect_episodes, stats.episodes, success_rate
    );
}
