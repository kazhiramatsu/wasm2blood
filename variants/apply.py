# apply.py NAME: changes the converter or the runtime
import sys
name=sys.argv[1]
def change(path,old,new):
    s=open(path).read(); assert s.count(old)==1,old; open(path,'w').write(s.replace(old,new))
if name=='norounds': change('converter/emit.blood','if is_loop { rounds_at_once(ir, label, body, e.known) } else { 1u32 }','1u32')
if name in ('jump','jumpall'):
    p='converter/emit.blood'
    change(p,"""        e.value(ir, index)
        e.put(" {")
    }
    e.open(MATCH_COST)
    let count = ir.count(arms)
""","""        above = padding(ir, arms)
        if above != 0 {
            e.put("std.i32.black_box(std.num.min(")
            e.value(ir, index)
            e.put(".to_u32(), ")
            e.number(above)
            e.put("u32).to_i32()) {")
        } else {
            e.value(ir, index)
            e.put(" {")
        }
    }
    e.open(MATCH_COST)
    let count = ir.count(arms)
    let written = 0u32
""")
    change(p,"""    let less: u32 = 0
    if byte_table(""","""    let less: u32 = 0
    let above: u32 = 0
    if byte_table(""")
    change(p,"""        let first = base
        let last = e.cases.len()
        while first < last {""","""        if above != 0 && written < 2 {
            for k in 0u32..TABLE_RANGES / 2 { e.cases.push(above + 1 + 2 * k + written) }
            written += 1
        }
        let first = base
        let last = e.cases.len()
        while first < last {""")
    change(p,"""/// Writes a `match`. In a state""","""/// LLVM makes a table of addresses only for so many ranges of values that lead to different places.
const TABLE_RANGES: u32 = 14

/// The number of values of a `br_table` that is worth a table of addresses but too small for LLVM to make one, or 0.
priv fn padding(ir: Arena, arms: ListId) -> u32 {
    let count = ir.count(arms)
    let (values, bodies, most) = (0u32, 0u32, 0u32)
    for i in 0..count {
        let n = ir.get(ir.item(arms, i))
        if n.kind == I32 {
            values += 1
            most = std.num.max(most, n.a)
        } else {
            bodies += 1
        }
    }
    if bodies < LEAST || values < LEAST || values >= TABLE_RANGES || most > 1000 || ir.get(ir.item(arms, 0)).kind != I32 { return 0 }
    most + 1
}

/// Writes a `match`. In a state""".replace('LEAST','4'))
