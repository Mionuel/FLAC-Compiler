use tracing::{debug, instrument};

use crate::opt::{
    available_expr::{AvailableExpressionsAnalysis, Expression},
    cfg::Cfg,
    liveness,
    solver::AnalysisResults,
};

use crate::wtac::wtac_ast::{Instruction, Value};

#[instrument(skip(cfg, res), level = "Debug")]
pub fn common_subexpression_elimination(
    cfg: &mut Cfg,
    res: &AnalysisResults<AvailableExpressionsAnalysis>,
) -> bool {
    let mut changed = false;
    let mut replacements:Vec<(Instruction, Instruction)> = Vec::new();

    for (block_id, block) in cfg.blocks.iter_mut() {
        for (i, instr) in block.lab_instructions.iter_mut() {

            let expression = match Expression::from_instr(instr) {
                Some(ex) => ex,
                None => continue,
            };

            let (dst, t) = match instr {
                Instruction::Binary { dst, t, .. }
                | Instruction::Unary { dst, t, .. } => {
                    (dst.clone(), t.clone())
                }
                _ => continue,
            };

            let dst_name = match liveness::def_of_instr(instr) {
                Some(name) => name,
                None => continue,
            };

            let facts = res.instr_in(*block_id, *i);


            let holder = facts
                .iter()
                .filter(|(e, _)| e == &expression)
                .map(|(_, holder)| holder)
                .min();


            if let Some(holder) = holder {

                if holder == &dst_name {
                    continue;
                }

                debug!(
                    "Instruction {}:{}: replacing {} with a copy from {}",
                    i, instr, dst_name, holder
                );

                let old_instr = instr.clone();

                *instr = Instruction::Copy {
                    src: Value::Var(holder.clone()),
                    dst,
                    t,
                };

                replacements.push((old_instr.clone(), instr.clone()));

                changed = true;
            }
        }
    }
    all_elimination(replacements);
    changed
}

fn all_elimination(res: Vec<(Instruction, Instruction)>){
    for repl in res{
        print!("  Before: {}", repl.0);
        println!("  After:  {}", repl.1);

        debug!("CSE: {} -> {}", repl.0, repl.1);
    }
}