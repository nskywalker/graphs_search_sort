use crate::graphs::Graph;
use ndarray::{array};

pub(crate) mod graphs;
fn main() {
    let m = array![
        [0, 1, 0, 1, 0, 0],
        [0, 0, 0, 0, 0, 1],
        [0, 1, 0, 0, 0, 0],
        [0, 0, 0, 0, 0, 1],
        [0, 0, 0, 0, 0, 0],
        [0, 0, 0, 0, 1, 0]
    ];
    let g = Graph::from(m);
    println!("demucron {:?}", g.demucron());
    println!("tarian {:?}", g.tarian());
}
