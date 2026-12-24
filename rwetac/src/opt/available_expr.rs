//! Available Expressions analysis as a forward, must dataflow analysis over the CFG

use crate::opt::cfg::Cfg;
use crate::opt::liveness;
use crate::opt::solver::Direction::Forwards;
use crate::opt::solver::{Analysis, Direction};
use crate::wtac::wtac_ast::{self as W, BinaryOp, Instruction, Value};
use std::cmp::{Ordering, PartialOrd};
use std::collections::{HashMap, HashSet};
use std::fmt::{Debug, Formatter};

// Useful commands:
// checkout the 9.2-dataflow demo and cargo run -q --bin rwetac -- --help
// - cargo run -q --bin rwetac -- --facts reaching demos/9.2-dataflow/01_gen_kill.eta (add dump to dump everything into a dir instead of stdout)
// - cargo run --bin rwetac -- --wtac demos/9.2-dataflow/01_gen_kill.eta (unoptimized WTAC)

#[derive(Debug, Clone)]
pub struct AvailableExpressionsAnalysis {
    globals: HashSet<String>,
}

impl AvailableExpressionsAnalysis {
    pub fn new(cfg: &Cfg) -> Self {
        Self {
            globals: cfg.globals.keys().cloned().collect(),
        }
    }
}

/// enum that models expressions so that the facts can operate on expressions directly
#[derive(Clone, Eq, Hash, PartialEq)]
pub enum Expression {
    Binary {
        op: BinaryOp,
        // DONE: on creation src1 and src2 are normalized so expressions like a + b and b + a are recognized as the same
        src1: Value,
        src2: Value,
    },
    Unary {
        op: W::UnaryOp,
        src: Value,
    },
}

impl Debug for Expression {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self {
            Expression::Binary { op, src1, src2 } => {
                write!(f, "Bop( {:?} {:?} {:?} )", src1, op, src2)
            }
            Expression::Unary { op, src } => {
                write!(f, "Uop( {:?} {:?} )", op, src)
            }
        }
    }
}

// normalize srcs by sorting them
// this makes it so a + b is the same as b + a, cuz when expressions are created they get normalized
// to a standard format, where src1 < src2
fn normalize_srcs(src1: Value, src2: Value, op: &BinaryOp) -> (Value, Value) {
    let commutative = matches!(
        op,
        BinaryOp::Add
            | BinaryOp::Eq
            | BinaryOp::And
            | BinaryOp::Mult
            | BinaryOp::Neq
            | BinaryOp::Or
    );

    // if the operation is commutative and can be sorted, then normalize
    if commutative && src1 > src2 {
        (src2, src1)
    } else {
        (src1, src2) // else don't touch it
    }
}

impl Expression {
    pub fn from_instr(instr: &Instruction) -> Option<Self> {
        // we are only interested in unary and binary instructions,
        // since they are the only ones that can contain expressions
        // others are not needed because in WTAC, for example, even if we have something like fun(a+b),
        // a + b will become a new binary instruction
        match instr {
            Instruction::Unary { op, src, dst: _, t } => {
                let e = Expression::Unary {
                    op: op.clone(),
                    src: src.clone(),
                };
                Some(e)
            }
            Instruction::Binary {
                op,
                src1,
                src2,
                dst: _,
                t,
            } => {
                let (src1, src2) = normalize_srcs(src1.clone(), src2.clone(), op);

                let e = Expression::Binary {
                    op: op.clone(),
                    src1,
                    src2,
                };
                Some(e)
            }
            _ => None,
        }
    }

    // returns true if the expression uses var_name in one of its operands
    pub fn uses_var(&self, var_name: &String) -> bool {
        let is_same_var = |v: &Value| {
            if let Value::Var(n) = v {
                n == var_name
            } else {
                false
            }
        };

        match &self {
            Expression::Binary { src1, src2, .. } => is_same_var(src1) || is_same_var(src2),
            Expression::Unary { src, .. } => is_same_var(src),
        }
    }

    // returns true if one of the operands of an expression is a global
    pub fn in_globals(&self, globals: &HashSet<String>) -> bool {
        let is_global = |v: &Value| {
            if let Value::Var(n) = v {
                globals.contains(n)
            } else {
                false
            }
        };

        match &self {
            Expression::Binary { src1, src2, .. } => is_global(src1) || is_global(src2),
            Expression::Unary { src, .. } => is_global(src),
        }
    }
}

/// The code in places is very similar to copies.rs, since both implement a forward must analysis
impl Analysis for AvailableExpressionsAnalysis {
    // String here identifies the holder of the expression
    // Example: t.0 = a.1 + b.2
    // results in (Bop(a.1 Add b.2), t.0), where t.0 is the holder
    // needed for the CSE
    type Fact = HashSet<(Expression, String)>;

    // same as copies.rs
    // implements an intersection because this is a forward analysis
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
        let mut out_fact = in_fact.clone();

        // KILL: if one of the operands or the holder (for CSE) change
        if let Some(def) = liveness::def_of_instr(lab_instr.1) {
            out_fact.retain(|(e, holder)| !e.uses_var(&def) && holder != &def)
        }

        // KILL: on a function call if one of the operands or the holder (for CSE) is a global
        // since we cannot examine functions directly we just kill any expressions that use globals
        if let Instruction::FCall { .. } = lab_instr.1 {
            out_fact.retain(|(e, holder)| {
                !e.in_globals(&self.globals) && !self.globals.contains(holder)
            })
        }

        // GEN: on any bop or uop instruction along with its holder (for CSE)
        // moved here because first KILL also checks holder != &def, GEN and KILL would cancel each other out
        if let (Some(e), Some(holder)) = (
            Expression::from_instr(lab_instr.1),
            liveness::def_of_instr(lab_instr.1),
        ) {
            // since gen was moved here, self updates like x = x + 1 should not be added
            // this guard prevents exactly that
            if !e.uses_var(&holder) {
                out_fact.insert((e, holder));
            }
        }

        out_fact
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
            let out = if *block_id == cfg.get_entry() {
                HashSet::new()
            } else {
                all_exprs.clone()
            };
            out_facts.insert(*block_id, out);
        }

        (in_facts, out_facts)
    }
}

fn all_exprs(cfg: &Cfg) -> HashSet<(Expression, String)> {
    let mut all_exprs = HashSet::new();

    for block in cfg.blocks.values() {
        for (_, instr) in &block.lab_instructions {
            if let (Some(e), Some(holder)) =
                (Expression::from_instr(instr), liveness::def_of_instr(instr))
            {
                all_exprs.insert((e, holder));
            }
        }
    }

    println!("expressions={:?}", all_exprs);

    all_exprs
}
