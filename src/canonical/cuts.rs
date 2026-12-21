//! The connections between open members.

use std::collections::HashMap;

use super::folding::Folding;
use crate::WriteError;

/// A leaf: members that only their cut connects to the rest of the part.
pub(super) struct Leaf {
    pub(super) cut: usize,
    pub(super) members: Vec<usize>,
}

/// Open members that open lines connect, not counting connections through a
/// cut.
struct Component {
    members: Vec<usize>,
    /// The cuts in the lines of the component. More than two are not kept.
    cuts: Vec<usize>,
}

/// A node of the graph in which every open member is next to its open lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Node {
    Member(usize),
    Line(usize),
}

/// A node on the path of the depth-first search.
struct Step {
    node: Node,
    parent: Option<Node>,
    /// The neighbours that are not yet visited, the next one last.
    next: Vec<Node>,
    /// The time of the first visit.
    time: usize,
    /// The earliest time that the node or its descendants reach otherwise.
    low: usize,
    children: usize,
    is_cut: bool,
}

impl Folding<'_> {
    /// The other member of all open lines of `member`, if there is only one.
    pub(super) fn only_neighbour(&mut self, member: usize) -> Result<Option<usize>, WriteError> {
        let (mut only, mut several) = (None, false);
        let mut steps = self.cluster.degree(member) + 1;
        // Never stop early: which line comes first depends on the input.
        for line in self.open_lines(member) {
            if self.count(line) > 2 {
                several = true;
                continue;
            }
            steps += self.cluster.width(line);
            let other = self.open_members(line).find(|&other| other != member);
            several |= only.is_some() && only != other;
            only = other;
        }
        self.work.charge(steps)?;
        Ok(only.filter(|_| !several))
    }

    /// Divide the open ones of `members` by the open lines that connect them.
    pub(super) async fn parts(&mut self, members: &[usize]) -> Result<Vec<Vec<usize>>, WriteError> {
        let components = self.components(members, &[]).await?;
        Ok(components.into_iter().map(|found| found.members).collect())
    }

    /// The leaves of a part, all of them with several members.
    pub(super) async fn leaves(&mut self, members: &[usize]) -> Result<Vec<Leaf>, WriteError> {
        let cuts = self.cuts(members).await?;
        if cuts.is_empty() {
            return Ok(Vec::new());
        }
        let components = self.components(members, &cuts).await?;
        Ok(components
            .into_iter()
            .filter_map(|found| match found.cuts[..] {
                [cut] => Some(Leaf {
                    cut,
                    members: found.members,
                }),
                _ => None,
            })
            .collect())
    }

    /// `cuts` is sorted.
    async fn components(
        &mut self,
        members: &[usize],
        cuts: &[usize],
    ) -> Result<Vec<Component>, WriteError> {
        let mut found = Vec::new();
        // bounded: the members and lines of one part.
        let mut seen = HashMap::new();
        for &start in members {
            if !self.is_open(start)
                || cuts.binary_search(&start).is_ok()
                || seen.insert(Node::Member(start), ()).is_some()
            {
                continue;
            }
            let mut component = Component {
                members: vec![start],
                cuts: Vec::new(),
            };
            let mut index = 0;
            while let Some(&member) = component.members.get(index) {
                index += 1;
                let mut steps = self.cluster.degree(member);
                for line in self.open_lines(member) {
                    if seen.insert(Node::Line(line), ()).is_some() {
                        continue;
                    }
                    steps += self.cluster.width(line);
                    for other in self.open_members(line) {
                        if cuts.binary_search(&other).is_ok() {
                            if component.cuts.len() < 2 && !component.cuts.contains(&other) {
                                component.cuts.push(other);
                            }
                        } else if seen.insert(Node::Member(other), ()).is_none() {
                            component.members.push(other);
                        }
                    }
                }
                self.work.charge(steps)?;
                self.work.pause().await;
            }
            found.push(component);
        }
        Ok(found)
    }

    /// The open members without which the part falls apart, sorted.
    ///
    /// This is the search of Hopcroft and Tarjan (1973), with a stack of its
    /// own.
    async fn cuts(&mut self, members: &[usize]) -> Result<Vec<usize>, WriteError> {
        let Some(&start) = members.iter().find(|&&member| self.is_open(member)) else {
            return Ok(Vec::new());
        };
        let mut cuts = Vec::new();
        // bounded: the members and lines of one part.
        let mut times: HashMap<Node, usize> = HashMap::new();
        let mut path = vec![self.step(Node::Member(start), None, &mut times)?];
        while let Some(step) = path.last_mut() {
            self.work.pause().await;
            let Some(next) = step.next.pop() else {
                let done = path.pop().expect("the step is there");
                let is_cut = if path.is_empty() {
                    done.children > 1
                } else {
                    done.is_cut
                };
                if let (Node::Member(member), true) = (done.node, is_cut) {
                    cuts.push(member);
                }
                if let Some(parent) = path.last_mut() {
                    parent.low = parent.low.min(done.low);
                    parent.is_cut |= done.low >= parent.time;
                }
                continue;
            };
            if Some(next) == step.parent {
                continue;
            }
            if let Some(&time) = times.get(&next) {
                step.low = step.low.min(time);
                continue;
            }
            step.children += 1;
            let parent = Some(step.node);
            path.push(self.step(next, parent, &mut times)?);
        }
        cuts.sort_unstable();
        Ok(cuts)
    }

    fn step(
        &mut self,
        node: Node,
        parent: Option<Node>,
        times: &mut HashMap<Node, usize>,
    ) -> Result<Step, WriteError> {
        let next: Vec<Node> = match node {
            Node::Member(member) => self.open_lines(member).map(Node::Line).collect(),
            Node::Line(line) => self.open_members(line).map(Node::Member).collect(),
        };
        let steps = match node {
            Node::Member(member) => self.cluster.degree(member),
            Node::Line(line) => self.cluster.width(line),
        };
        self.work.charge(size_of::<Node>() * (steps + 1))?;
        let time = times.len();
        times.insert(node, time);
        Ok(Step {
            node,
            parent,
            next,
            time,
            low: time,
            children: 0,
            is_cut: false,
        })
    }
}
