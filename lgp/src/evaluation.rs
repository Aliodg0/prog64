use env::{Environment, cartpole::CartPole, pcgrng::PCGRng};

use crate::{
    interpreter,
    program::{Program, ProgramError},
};

const MAX_STEPS: usize = 500; // un épisode s'arrête là au maximum

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EvaluationError {
    EmptyEpisodes,
    Program(ProgramError),
}

impl From<ProgramError> for EvaluationError {
    fn from(err: ProgramError) -> Self {
        Self::Program(err)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct EvaluationStats {
    pub episodes: usize,
    pub mean_score: f32,
    pub min_score: f32,
    pub max_score: f32,
    pub standard_deviation: f32,
    pub perfect_episodes: usize, // ceux qui ont tenu jusqu'au bout
}

// Exécute un épisode complet de CartPole et retourne le score cumulé
pub fn evaluate_episode(program: &Program, seed: u64) -> Result<f32, EvaluationError> {
    let mut rng = PCGRng::seed(seed);
    let mut env = CartPole::default();
    let mut state = env.reset(&mut rng);
    let mut score = 0.0;

    for _ in 0..MAX_STEPS {
        // le programme sort un float, on le transforme en action 0 ou 1
        let action = if interpreter::execute(program, state)? > 0.0 {
            1.0
        } else {
            0.0
        };
        let (next_state, reward, done) = env.step(action, &mut rng);
        score += reward;
        state = next_state;
        if done {
            break;
        }
    }

    Ok(score)
}

// Évalue un programme sur plusieurs épisodes et calcule les statistiques associées
pub fn evaluate_statistics(
    program: &Program,
    episodes: usize,
    seed: u64,
) -> Result<EvaluationStats, EvaluationError> {
    // sinon on diviserait par 0 plus bas
    if episodes == 0 {
        return Err(EvaluationError::EmptyEpisodes);
    }

    // une seed différente par épisode (seed, seed+1, ...)
    let scores: Vec<f32> = (0..episodes)
        .map(|i| evaluate_episode(program, seed.wrapping_add(i as u64)))
        .collect::<Result<_, _>>()?;

    let n = episodes as f32;
    let mean_score = scores.iter().sum::<f32>() / n;
    // f32 n'implémente pas Ord, donc reduce au lieu de min() / max()
    let min_score = scores.iter().copied().reduce(f32::min).unwrap();
    let max_score = scores.iter().copied().reduce(f32::max).unwrap();

    let variance = scores
        .iter()
        .map(|&s| (s - mean_score).powi(2))
        .sum::<f32>()
        / n;
    let perfect_episodes = scores.iter().filter(|&&s| s >= MAX_STEPS as f32).count();

    Ok(EvaluationStats {
        episodes,
        mean_score,
        min_score,
        max_score,
        standard_deviation: variance.sqrt(), // écart-type = racine de la variance
        perfect_episodes,
    })
}

// Raccourci pour obtenir uniquement le score moyen
pub fn evaluate(program: &Program, episodes: usize, seed: u64) -> Result<f32, EvaluationError> {
    Ok(evaluate_statistics(program, episodes, seed)?.mean_score)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instruction::{Instruction, Operation, Source};

    // programme bidon, juste pour avoir quelque chose à exécuter
    fn dummy_program() -> Program {
        let instr = Instruction {
            operation: Operation::Add,
            destination: 0,
            a: Source::Input(0),
            b: Source::Input(2),
        };
        Program::new([instr; 5]).unwrap()
    }

    #[test]
    fn test_evaluation_and_determinism() {
        let prog = dummy_program();

        let ep_score = evaluate_episode(&prog, 42).unwrap();
        assert!(ep_score > 0.0 && ep_score <= MAX_STEPS as f32);

        // deux fois la même seed => même score
        let s1 = evaluate(&prog, 5, 42).unwrap();
        let s2 = evaluate(&prog, 5, 42).unwrap();
        assert_eq!(s1, s2);
        assert!(s1 > 0.0 && s1 <= MAX_STEPS as f32);

        assert_eq!(evaluate(&prog, 0, 42), Err(EvaluationError::EmptyEpisodes));
    }
}
