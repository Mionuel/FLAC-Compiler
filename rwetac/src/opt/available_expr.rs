//! Available Expressions analysis as a forward, must dataflow analysis over the CFG

use crate::opt::cfg::Cfg;
use crate::opt::solver::{Analysis, Direction};
use std::collections::{HashMap, HashSet};
use crate::opt::solver::Direction::Forwards;
use crate::wtac::wtac_ast::{self as W, Instruction};

// Useful commands:
// checkout the 9.2-dataflow demo and cargo run -q --bin rwetac -- --help
// - cargo run -q --bin rwetac -- --facts reaching demos/9.2-dataflow/01_gen_kill.eta (add dump to dump everything into a dir instead of stdout)
// - cargo run --bin rwetac -- --wtac demos/9.2-dataflow/01_gen_kill.eta (unoptimized WTAC)

#[derive(Debug, Clone)]
pub struct AvailableExpressionsAnalysis;

impl AvailableExpressionsAnalysis {
    pub fn new() -> Self {
        Self
    }
}

/// enum that models expressions so that the facts can operate on expressions directly
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum Expression {
    Binary {
        op: W::BinaryOp,
        // TODO: on creation sort src1 and src2 so expressions like a + b and b + a are recognized as the same
        src1: W::Value,
        src2: W::Value,
        t: W::WType, // type allows to discriminate between bools and co. (I32) and ints (I64). check src/wtac/wtac_ast
    },
    Unary {
        op: W::UnaryOp,
        src: W::Value,
        t: W::WType,
    },
}

impl Analysis for AvailableExpressionsAnalysis {
    // TODO: maybe change to (Expression, String) for reasons
    type Fact = HashSet<Expression>;

    fn combine(&self, facts: &[&Self::Fact]) -> Self::Fact {
        todo!()
    }

    fn flow(&self, in_fact: &Self::Fact, lab_instr: (usize, &Instruction)) -> Self::Fact {
        todo!()
    }

    fn direction() -> Direction {
        Forwards
    }

    fn initial_fact(&self) -> Self::Fact {
        HashSet::new()
    }

    fn init_facts(&self, cfg: &Cfg) -> (HashMap<usize, Self::Fact>, HashMap<usize, Self::Fact>) {
        todo!()
    }
}
