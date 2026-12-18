//! Available Expressions analysis as a forward, must dataflow analysis over the CFG

use crate::opt::cfg::Cfg;
use crate::opt::solver::{Analysis, Direction};
use crate::wtac::wtac_ast::Instruction;
use std::collections::HashMap;

pub struct AvailableExpressionsAnalysis;
impl Analysis for AvailableExpressionsAnalysis {
    type Fact = ();

    fn combine(&self, facts: &[&Self::Fact]) -> Self::Fact {
        todo!()
    }

    fn flow(&self, in_fact: &Self::Fact, lab_instr: (usize, &Instruction)) -> Self::Fact {
        todo!()
    }

    fn direction() -> Direction {
        todo!()
    }

    fn initial_fact(&self) -> Self::Fact {
        todo!()
    }

    fn init_facts(&self, cfg: &Cfg) -> (HashMap<usize, Self::Fact>, HashMap<usize, Self::Fact>) {
        todo!()
    }
}
