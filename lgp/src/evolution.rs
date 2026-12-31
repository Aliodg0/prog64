use crate::{
    evaluation::{self, EvaluationError},
    program::Program,
};
use env::pcgrng::PCGRng;

const PROGRAM_BITS: usize = 55;
const PROGRAM_MASK: u64 = (1u64 << PROGRAM_BITS) - 1; // les 55 bits de poids faible à 1

#[derive(Debug, Clone, Copy)]
pub struct EvolutionConfig {
    pub population_size: usize,
    pub generations: usize,
    pub survival_rate: f32, // part de la population qu'on garde
    pub mutation_rate: f32, // proba d'inverser chaque bit
    pub episodes: usize,
    pub seed: u64,
}

#[derive(Debug, Clone, Copy)]
pub struct EvolutionResult {
    pub best_program: Program,
    pub best_score: f32,
    pub best_generation: usize,
    pub evaluations: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvolutionError {
    InvalidPopulationSize,
    InvalidGenerationCount,
    InvalidSurvivalRate,
    InvalidMutationRate,
    InvalidEpisodeCount,
    Evaluation(EvaluationError),
}

// permet d'utiliser ? sur evaluate()
impl From<EvaluationError> for EvolutionError {
    fn from(err: EvaluationError) -> Self {
        Self::Evaluation(err)
    }
}

#[derive(Debug, Clone, Copy)]
struct Individual {
    program: Program,
    score: f32,
}

fn random_program(rng: &mut PCGRng) -> Program {
    // next_u32 donne que 32 bits, on en colle deux et on coupe à 55
    let bits = (((rng.next_u32() as u64) << 32) | (rng.next_u32() as u64)) & PROGRAM_MASK;
    Program::from_bits(bits).unwrap()
}

fn mutate(program: Program, rate: f32, rng: &mut PCGRng) -> Program {
    let mut bits = program.bits();
    for bit in 0..PROGRAM_BITS {
        // nombre aléatoire entre 0 et 1 (1 exclu)
        if (rng.next_u32() as f64 / (u32::MAX as f64 + 1.0)) < rate as f64 {
            bits ^= 1u64 << bit; // XOR = on inverse ce bit
        }
    }
    Program::from_bits(bits).unwrap()
}

pub fn run(config: EvolutionConfig) -> Result<EvolutionResult, EvolutionError> {
    // vérification des paramètres
    if config.population_size < 2 {
        return Err(EvolutionError::InvalidPopulationSize);
    }
    if config.generations == 0 {
        return Err(EvolutionError::InvalidGenerationCount);
    }
    if !(config.survival_rate > 0.0 && config.survival_rate <= 1.0) {
        return Err(EvolutionError::InvalidSurvivalRate);
    }
    if !(config.mutation_rate >= 0.0 && config.mutation_rate <= 1.0) {
        return Err(EvolutionError::InvalidMutationRate);
    }
    if config.episodes == 0 {
        return Err(EvolutionError::InvalidEpisodeCount);
    }

    let mut rng = PCGRng::seed(config.seed);
    let mut pop: Vec<Individual> = (0..config.population_size)
        .map(|_| Individual {
            program: random_program(&mut rng),
            score: 0.0,
        })
        .collect();

    // arrondi au-dessus, et toujours au moins 1
    let survivors = ((config.population_size as f32 * config.survival_rate).ceil() as usize)
        .clamp(1, config.population_size);

    let mut best = Individual {
        program: pop[0].program,
        score: f32::NEG_INFINITY,
    };
    let mut best_generation = 0;

    for generation in 0..config.generations {
        for ind in &mut pop {
            // même seed pour tous, pour que la comparaison soit juste
            ind.score = evaluation::evaluate(&ind.program, config.episodes, config.seed)?;
        }

        // tri du meilleur au moins bon, les bits départagent les égalités
        pop.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.program.bits().cmp(&b.program.bits()))
        });

        if pop[0].score > best.score {
            best = pop[0];
            best_generation = generation;
        }

        // à la dernière génération pas besoin de refaire une population
        if generation + 1 < config.generations {
            let mut next_pop = pop[..survivors].to_vec();
            while next_pop.len() < config.population_size {
                // parent pris au hasard parmi les survivants
                let parent = pop[(rng.next_u32() as usize) % survivors];
                next_pop.push(Individual {
                    program: mutate(parent.program, config.mutation_rate, &mut rng),
                    score: 0.0,
                });
            }
            pop = next_pop;
        }
    }

    Ok(EvolutionResult {
        best_program: best.program,
        best_score: best.score,
        best_generation,
        evaluations: config.population_size * config.generations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evolution() {
        let cfg = EvolutionConfig {
            population_size: 8,
            generations: 3,
            survival_rate: 0.25,
            mutation_rate: 0.02,
            episodes: 1,
            seed: 42,
        };
        let r1 = run(cfg).unwrap();
        let r2 = run(cfg).unwrap();

        assert!(r1.best_score > 0.0 && r1.best_score <= 500.0);
        assert_eq!(r1.evaluations, 24); // 8 individus x 3 générations
        assert_eq!(r1.best_program, r2.best_program); // même seed donc même résultat

        // paramètres invalides
        assert_eq!(
            run(EvolutionConfig {
                population_size: 1,
                ..cfg
            })
            .unwrap_err(),
            EvolutionError::InvalidPopulationSize
        );
        assert_eq!(
            run(EvolutionConfig {
                mutation_rate: 1.5,
                ..cfg
            })
            .unwrap_err(),
            EvolutionError::InvalidMutationRate
        );
    }
}
