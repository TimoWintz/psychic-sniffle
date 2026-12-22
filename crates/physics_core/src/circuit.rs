//! Direct-current circuits: resistances, supplies and plain connections joined at nodes.
//!
//! The solver is nodal analysis with one extra unknown for each supply's current, so a supply may be
//! ideal (no resistance of its own). Plain connections join their two nodes into one before anything
//! is solved, so a copper bar never needs a made-up small resistance. Parts of a circuit that nothing
//! joins are solved apart, each against a node of its own.

use thiserror::Error;

/// A node: a point of the circuit where parts meet.
pub type Node = usize;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    /// Resistance in ohm, always positive.
    Resistor(f64),
    /// Pushes current out of the part's second node: its voltage with nothing drawing on it, and its
    /// own resistance in ohm (0 for an ideal one).
    Supply { emf: f64, internal: f64 },
}

/// What a part was given when it was added, to look its current up again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartId(usize);

#[derive(Clone, Debug, Default)]
pub struct Circuit {
    nodes: usize,
    parts: Vec<(Node, Node, Part)>,
    joins: Vec<(Node, Node)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum CircuitError {
    /// A supply with no resistance of its own is joined straight across, or against another.
    #[error("a supply with no resistance of its own is short-circuited")]
    Shorted,
}

/// A solved circuit.
#[derive(Clone, Debug, PartialEq)]
pub struct Solved {
    /// Voltage of each node, against the lowest-numbered node it is connected to.
    voltage: Vec<f64>,
    /// Current through each part, from its first node to its second.
    current: Vec<f64>,
}

impl Solved {
    /// The voltage of `a` above `b`. Only means something when a path joins them.
    pub fn volts(&self, a: Node, b: Node) -> f64 {
        self.voltage[a] - self.voltage[b]
    }

    /// The current through a part, from its first node to its second. A supply driving a circuit has a
    /// positive one.
    pub fn amps(&self, part: PartId) -> f64 {
        self.current[part.0]
    }
}

/// The set each node belongs to once every pair in `pairs` is joined, as the set's lowest node.
fn joined(nodes: usize, pairs: impl Iterator<Item = (Node, Node)>) -> Vec<Node> {
    let mut of: Vec<Node> = (0..nodes).collect();
    for (a, b) in pairs {
        let (low, high) = (of[a].min(of[b]), of[a].max(of[b]));
        if low != high {
            for set in &mut of {
                if *set == high {
                    *set = low;
                }
            }
        }
    }
    of
}

impl Circuit {
    pub fn new(nodes: usize) -> Self {
        Circuit { nodes, ..Circuit::default() }
    }

    fn add(&mut self, a: Node, b: Node, part: Part) -> PartId {
        assert!(a < self.nodes && b < self.nodes, "the circuit has {} nodes", self.nodes);
        self.parts.push((a, b, part));
        PartId(self.parts.len() - 1)
    }

    /// A resistance between two nodes. One of 0 ohm is a plain connection: use [`Circuit::join`].
    pub fn resistor(&mut self, a: Node, b: Node, ohms: f64) -> PartId {
        assert!(ohms > 0.0 && ohms.is_finite(), "a resistor needs a positive resistance, not {ohms}");
        self.add(a, b, Part::Resistor(ohms))
    }

    /// A supply that pushes current out at `positive` and takes it back at `negative`.
    pub fn supply(&mut self, negative: Node, positive: Node, emf: f64, internal: f64) -> PartId {
        assert!(internal >= 0.0, "a supply's own resistance can't be negative");
        self.add(negative, positive, Part::Supply { emf, internal })
    }

    /// A plain connection with no resistance, such as a copper bar.
    pub fn join(&mut self, a: Node, b: Node) {
        assert!(a < self.nodes && b < self.nodes, "the circuit has {} nodes", self.nodes);
        self.joins.push((a, b));
    }

    /// Whether anything joins two nodes, directly or through other parts.
    pub fn connected(&self, a: Node, b: Node) -> bool {
        let of = joined(self.nodes, self.joins.iter().copied().chain(self.parts.iter().map(|&(a, b, _)| (a, b))));
        of[a] == of[b]
    }

    pub fn solve(&self) -> Result<Solved, CircuitError> {
        // Plain connections make their nodes one.
        let point = joined(self.nodes, self.joins.iter().copied());
        // One node of each separate piece is held at zero.
        let piece = joined(self.nodes, self.joins.iter().copied().chain(self.parts.iter().map(|&(a, b, _)| (a, b))));
        // The unknowns: the voltage of every point that isn't held, then each supply's current.
        let mut column = vec![None; self.nodes];
        let mut unknowns = 0;
        for node in 0..self.nodes {
            if point[node] == node && piece[node] != node {
                column[node] = Some(unknowns);
                unknowns += 1;
            }
        }
        let at = |node: Node| column[point[node]];
        let supplies: Vec<usize> = (0..self.parts.len()).filter(|&i| matches!(self.parts[i].2, Part::Supply { .. })).collect();
        let first_supply = unknowns;
        unknowns += supplies.len();

        let mut rows = vec![vec![0.0; unknowns + 1]; unknowns];
        for &(a, b, part) in &self.parts {
            if let Part::Resistor(ohms) = part {
                let g = 1.0 / ohms;
                let (a, b) = (at(a), at(b));
                if let Some(a) = a {
                    rows[a][a] += g;
                }
                if let Some(b) = b {
                    rows[b][b] += g;
                }
                if let (Some(a), Some(b)) = (a, b) {
                    rows[a][b] -= g;
                    rows[b][a] -= g;
                }
            }
        }
        for (k, &i) in supplies.iter().enumerate() {
            let (a, b, Part::Supply { emf, internal }) = self.parts[i] else { unreachable!("only supplies are listed") };
            let own = first_supply + k;
            // Its current leaves the first node and enters the second.
            if let Some(a) = at(a) {
                rows[a][own] += 1.0;
                rows[own][a] -= 1.0;
            }
            if let Some(b) = at(b) {
                rows[b][own] -= 1.0;
                rows[own][b] += 1.0;
            }
            // V(b) - V(a) = emf - I r
            rows[own][own] += internal;
            rows[own][unknowns] = emf;
        }
        let x = eliminate(rows).ok_or(CircuitError::Shorted)?;

        let voltage: Vec<f64> = (0..self.nodes).map(|n| at(n).map_or(0.0, |c| x[c])).collect();
        let current = (0..self.parts.len())
            .map(|i| match self.parts[i] {
                (a, b, Part::Resistor(ohms)) => (voltage[a] - voltage[b]) / ohms,
                (..) => x[first_supply + supplies.iter().position(|&s| s == i).expect("every supply is listed")],
            })
            .collect();
        Ok(Solved { voltage, current })
    }
}

/// Solve a square set of linear equations (each row its coefficients, then its right-hand side) by
/// elimination with partial pivoting. `None` if it has no single solution.
fn eliminate(mut rows: Vec<Vec<f64>>) -> Option<Vec<f64>> {
    let n = rows.len();
    for i in 0..n {
        let pivot = (i..n).max_by(|&a, &b| rows[a][i].abs().total_cmp(&rows[b][i].abs()))?;
        if rows[pivot][i].abs() < 1e-12 {
            return None;
        }
        rows.swap(i, pivot);
        let (done, below) = rows.split_at_mut(i + 1);
        let row = &done[i];
        for other in below {
            let factor = other[i] / row[i];
            if factor != 0.0 {
                for (o, r) in other.iter_mut().zip(row).skip(i) {
                    *o -= factor * r;
                }
            }
        }
    }
    let mut x = vec![0.0; n];
    for i in (0..n).rev() {
        let known: f64 = (i + 1..n).map(|k| rows[i][k] * x[k]).sum();
        x[i] = (rows[i][n] - known) / rows[i][i];
    }
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-9 * (1.0 + b.abs()), "{a} is not {b}");
    }

    #[test]
    fn resistances_in_a_row_add() {
        let mut c = Circuit::new(4);
        let supply = c.supply(0, 1, 12.0, 0.5);
        let parts = [c.resistor(1, 2, 1.0), c.resistor(2, 3, 2.0), c.resistor(3, 0, 2.5)];
        let s = c.solve().unwrap();
        close(s.amps(supply), 2.0);
        for part in parts {
            close(s.amps(part), 2.0);
        }
        // The supply gives less than its emf, and the rest is shared out round the loop.
        close(s.volts(1, 0), 11.0);
        close(s.volts(1, 2) + s.volts(2, 3) + s.volts(3, 0), 11.0);
    }

    #[test]
    fn resistances_side_by_side_share_one_voltage() {
        let mut c = Circuit::new(2);
        let supply = c.supply(0, 1, 6.0, 0.0);
        let (a, b, d) = (c.resistor(1, 0, 2.0), c.resistor(1, 0, 3.0), c.resistor(1, 0, 6.0));
        let s = c.solve().unwrap();
        close(s.amps(a), 3.0);
        close(s.amps(b), 2.0);
        close(s.amps(d), 1.0);
        close(s.amps(supply), 6.0);
    }

    #[test]
    fn a_bridge_that_is_no_mix_of_the_two_solves_too() {
        // An unbalanced bridge: no series and parallel steps reduce it. Checked by Kirchhoff's laws.
        let mut c = Circuit::new(4);
        let supply = c.supply(0, 3, 10.0, 0.7);
        let (a, b) = (c.resistor(3, 1, 2.0), c.resistor(3, 2, 5.0));
        let (d, e) = (c.resistor(1, 0, 4.0), c.resistor(2, 0, 1.0));
        let middle = c.resistor(1, 2, 3.0);
        let s = c.solve().unwrap();
        close(s.amps(supply), s.amps(a) + s.amps(b));
        close(s.amps(a), s.amps(d) + s.amps(middle));
        close(s.amps(e), s.amps(b) + s.amps(middle));
        close(s.volts(3, 0), 10.0 - 0.7 * s.amps(supply));
        assert!(s.amps(middle).abs() > 0.1);
    }

    #[test]
    fn a_plain_connection_makes_its_ends_one() {
        // A copper bar across a lamp takes all of its current.
        let mut c = Circuit::new(3);
        let supply = c.supply(0, 1, 9.0, 0.0);
        let bar = c.resistor(1, 2, 3.0);
        let lamp = c.resistor(2, 0, 6.0);
        close(c.solve().unwrap().amps(supply), 1.0);
        c.join(2, 0);
        let s = c.solve().unwrap();
        close(s.amps(lamp), 0.0);
        close(s.amps(bar), 3.0);
        close(s.volts(2, 0), 0.0);
    }

    #[test]
    fn what_nothing_joins_carries_nothing() {
        let mut c = Circuit::new(5);
        let supply = c.supply(0, 1, 24.0, 0.5);
        // A lamp on its own, and one joined to the supply at one end only.
        let (alone, dangling) = (c.resistor(2, 3, 4.0), c.resistor(1, 4, 4.0));
        assert!(!c.connected(1, 2) && c.connected(0, 4));
        let s = c.solve().unwrap();
        for part in [supply, alone, dangling] {
            close(s.amps(part), 0.0);
        }
        close(s.volts(1, 0), 24.0);
        close(s.volts(4, 0), 24.0);
    }

    #[test]
    fn a_short_circuit_is_limited_only_by_the_supply() {
        let mut c = Circuit::new(2);
        let supply = c.supply(0, 1, 24.0, 0.5);
        c.join(0, 1);
        close(c.solve().unwrap().amps(supply), 48.0);
        // With no resistance anywhere, no current is the answer.
        let mut ideal = Circuit::new(2);
        ideal.supply(0, 1, 24.0, 0.0);
        ideal.join(0, 1);
        assert_eq!(ideal.solve(), Err(CircuitError::Shorted));
    }
}
