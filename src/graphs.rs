use std::collections::{LinkedList};

use ndarray::{Array2, Axis};

pub struct Graph {
    matrix: Array2::<i32>,
}

#[derive(PartialEq, Debug)]
enum State {
    None,
    Seen,
    Completed,
}

impl Graph {
    pub fn from(matrix_: Array2::<i32>) -> Graph {
        Graph {matrix: matrix_}
    }

    pub fn demucron(&self) -> LinkedList<Vec<i32>> {
        let mut res = LinkedList::new();
        let mut col_sum = vec![];
        for s in self.matrix.sum_axis(Axis(0)) {
            col_sum.push((State::None, s));
        }
        loop {
            let mut zero_vertex = LinkedList::new();
            for (num, (status, sum)) in col_sum.iter_mut().enumerate() {
                if *sum == 0 && *status != State::Completed {
                    zero_vertex.push_back(num);
                    *status = State::Completed;
                }
            }
            if zero_vertex.is_empty() {
                break;
            }
            for zero_v in zero_vertex {
                for (i, val) in self.matrix.row(zero_v).iter().enumerate() {
                    if *val != 0 {
                        col_sum[i].1 -= 1;
                    }
                }
            }
            let r: Vec<i32> = col_sum.iter().map(|(_, s)| {*s as i32 }).collect();
            res.push_back(r);
        }
        res
    }

    fn dfs(&self, v: usize, vertex: &mut Vec<State>, path: &mut LinkedList<i32>) -> bool {
        vertex[v] = State::Seen;
        for i in 0..vertex.len() {
            if self.matrix[(v, i)] == 0 {
                continue;
            }
            if vertex[i] == State::None {
                if !self.dfs(i, vertex, path) {
                    return false;
                }
            }
        }
        vertex[v] = State::Completed;
        path.push_front((v + 1) as i32);
        true
    }

    pub fn tarian(&self) -> LinkedList<i32> {
        let mut res = LinkedList::new();
        let mut vertex = Vec::with_capacity(self.matrix.dim().0);
        for _ in 0..vertex.capacity() {
            vertex.push(State::None);
        }
        for i in 0..vertex.len() {
            if vertex[i] == State::None {
                if !self.dfs(i, &mut vertex, &mut res) {
                    return res;
                }
            }
        }
        res
    }
}