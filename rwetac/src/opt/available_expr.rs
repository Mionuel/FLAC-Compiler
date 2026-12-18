//! Available Expressions analysis as a forward, must dataflow analysis over the CFG

use std::cmp::{Ordering, PartialOrd};
use crate::opt::cfg::Cfg;
use crate::opt::solver::{Analysis, Direction};
use std::collections::{HashMap, HashSet};
use crate::opt::solver::Direction::Forwards;
use crate::wtac::wtac_ast::{self as W, BinaryOp, Instruction, Value};

// Useful commands:
// checkout the 9.2-dataflow demo and cargo run -q --bin rwetac -- --help
// - cargo run -q --bin rwetac -- --facts reaching demos/9.2-dataflow/01_gen_kill.eta (add dump to dump everything into a dir instead of stdout)
// - cargo run --bin rwetac -- --wtac demos/9.2-dataflow/01_gen_kill.eta (unoptimized WTAC)

// TODO: maybe add globals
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

/// The code in places is very similar to copies.rs, since both implement a forward must analysis
impl Analysis for AvailableExpressionsAnalysis {
    // TODO: maybe change to (Expression, String) for reasons
    type Fact = HashSet<Expression>;

    // same as copies.rs
    fn combine(&self, facts: &[&Self::Fact]) -> Self::Fact {
        let mut all_set = HashSet::new();

        // Start with the union of all facts, then keep only the copies that
        // are in every fact.
        for fact in facts {
            all_set.extend(fact.iter().cloned());
        }
        for fact in facts {
            all_set.retain(|x| fact.contains(x));
        }
        all_set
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

    // inspired heavily by copies.rs
    fn init_facts(&self, cfg: &Cfg) -> (HashMap<usize, Self::Fact>, HashMap<usize, Self::Fact>) {
        let mut in_facts = HashMap::new();
        let mut out_facts = HashMap::new();

        let all_exprs = all_exprs(cfg);

        // The in-facts are recomputed from the predecessors, except at the entry.
        // from what I understood this helps the solver deal correctly both with
        // - entry nodes (no predecessors)
        // - loop nodes (yes predecessors)
        for block_id in cfg.blocks.keys() {
            in_facts.insert(*block_id, self.initial_fact());
            let out = if *block_id == cfg.get_entry() { HashSet::new() } else { all_exprs.clone() };
            out_facts.insert(*block_id, out);
        }

        (in_facts, out_facts)
    }
}

// normalize srcs by sorting them
// this makes it so a + b is the same as b + a, cuz when expressions are created they get normalized
// to a standard format, where src1 > src2
fn normalize_srcs(src1: Value, src2: Value, op: &BinaryOp) -> (Value, Value) {
    let commutative =  matches!(
        op,
        BinaryOp::Add | BinaryOp::Eq | BinaryOp::And | BinaryOp::Mult | BinaryOp::Neq | BinaryOp::Or);

    // if the operation is not commutative then normalize
    if commutative && src1 > src2  {
        (src2, src1)
    } else {
        (src1, src2) // else don't touch it
    }
}

fn all_exprs(cfg: &Cfg) -> HashSet<Expression> {
    let mut all_exprs = HashSet::new();

    for block in cfg.blocks.values() {
        for (_, instr) in &block.lab_instructions {
            match instr {
                Instruction::Unary { op, src, dst: _, t } => {
                    let e = Expression::Unary { op: op.clone(), src: src.clone(), t: t.clone()};
                    all_exprs.insert(e);
                }
                Instruction::Binary { op, src1, src2, dst: _, t } => {
                    let (src1, src2) = normalize_srcs(src1.clone(), src2.clone(), op);

                    let e = Expression::Binary {
                        op: op.clone(),
                        src1,
                        src2,
                        t: t.clone()
                    };
                    all_exprs.insert(e);
                }
                _ => {}
            }
        }
    }

    println!("expressions={:?}", all_exprs);

    all_exprs
}