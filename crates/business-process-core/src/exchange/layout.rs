//! Where everything stands in a drawing. Time goes from left to right, and each lane has rows.
//!
//! Steps stand in columns. Between two columns is a gap, in which every flow that turns has a line
//! of its own. A flow goes through a row only where no step stands. If there is no such row, or if
//! it leads back, it has a line of its own below the rows of the lane. So no flow crosses a step.

use std::collections::{BTreeMap, BTreeSet};

use super::model::{Edge, Model, Node, Shape};
use super::text::{LINE, height};

const LEFT: usize = 160;
const TOP: usize = 80;
/// The strip with the name of the pool or of a lane.
const HEAD: usize = 30;
const PAD: usize = 12;
const LABEL: usize = 90;
/// The width for the name of an event or a gateway.
const NAME: usize = 110;
const WORK: usize = 120;
const BORDER: usize = 130;
const EVENT: usize = 36;
const GATEWAY: usize = 50;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Area {
    pub(super) x: usize,
    pub(super) y: usize,
    pub(super) width: usize,
    pub(super) height: usize,
}

impl Area {
    const fn middle(&self) -> usize {
        self.y + self.height / 2
    }

    const fn bottom(&self) -> usize {
        self.y + self.height
    }

    const fn right(&self) -> usize {
        self.x + self.width
    }
}

#[derive(Debug, Default)]
pub(super) struct Layout {
    pub(super) pool: Area,
    pub(super) lanes: Vec<Area>,
    pub(super) nodes: Vec<Area>,
    /// The names that stand beside their nodes.
    pub(super) names: Vec<Option<Area>>,
    pub(super) flows: Vec<Line>,
}

/// The corners of a flow, and where its label stands.
pub(super) type Line = (Vec<(usize, usize)>, Option<Area>);

/// Row `row` of lane `lane`.
type Row = (usize, usize);

/// A place on the horizontal line, before the widths are known.
#[derive(Clone, Copy)]
enum Across {
    Right(usize),
    Left(usize),
    /// Where the line of an exception begins.
    Border(usize),
    Gap(usize, usize),
}

/// A place on the vertical line, before the heights are known.
#[derive(Clone, Copy)]
enum Down {
    Middle(usize),
    Bottom(usize),
    /// Below the names of the exceptions of an activity.
    Under(usize),
    Channel(usize, usize),
}

/// Where the label of a flow stands.
#[derive(Clone, Copy)]
enum Spot {
    /// In this gap, above the middle of this row, so high above it.
    Row(usize, Row, usize),
    Channel(usize, usize, usize),
}

struct Way {
    points: Vec<(Across, Down)>,
    label: Option<Spot>,
}

/// How high a line runs in a gap: in the middle of a row, or below the names of the exceptions there.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Middle(Row),
    Under(Row),
}

/// An upright line in a gap. It can have a line to its left, and lines to its right.
#[derive(Clone, Copy)]
struct Turn {
    left: Option<Level>,
    right: [Option<Level>; 2],
}

struct Plan<'m, 'a> {
    model: &'m Model<'a>,
    columns: Vec<usize>,
    rows: Vec<Row>,
    /// The cells that a step has, or a flow with the step to which it leads.
    cells: BTreeMap<(Row, usize), usize>,
    /// The lines of each gap, and whether a label stands in it.
    lines: Vec<Vec<Turn>>,
    labeled: Vec<bool>,
    /// How high the labels are above the middle of each row in each gap.
    above: BTreeMap<(Row, usize), usize>,
    /// The heights of the lines below the rows of each lane.
    channels: Vec<Vec<usize>>,
}

fn borders(model: &Model<'_>, host: usize) -> Vec<usize> {
    let nodes = model.nodes.iter().enumerate();
    let borders = nodes.filter(|(_, node)| node.shape == Shape::Border(host));
    borders.map(|(place, _)| place).collect()
}

fn size(model: &Model<'_>, place: usize, node: &Node<'_>) -> (usize, usize) {
    match node.shape {
        Shape::Task(_) => {
            let width = WORK.max(borders(model, place).len() * BORDER);
            let text = height(node.record.text("name"), width - 2 * PAD);
            (width, (text + 2 * PAD).max(80))
        },
        Shape::Gateway(_) => (GATEWAY, GATEWAY),
        _ => (EVENT, EVENT),
    }
}

/// Where the name of an exception ends, below its activity.
fn border_name(node: &Node<'_>) -> usize {
    let text = height(node.record.text("name"), BORDER - 42);
    (6 + text).max(EVENT / 2 + 4)
}

impl<'m, 'a> Plan<'m, 'a> {
    fn new(model: &'m Model<'a>) -> Self {
        let columns = columns(model);
        let gaps = columns.iter().max().map_or(1, |last| last + 2);
        let mut plan = Self {
            model,
            columns,
            rows: vec![(0, 0); model.nodes.len()],
            cells: BTreeMap::new(),
            lines: vec![Vec::new(); gaps],
            labeled: vec![false; gaps],
            above: BTreeMap::new(),
            channels: vec![Vec::new(); model.lanes.len().max(1)],
        };
        plan.set_rows();
        plan
    }

    fn column(&self, node: usize) -> usize {
        self.columns.get(node).copied().unwrap_or_default()
    }

    fn row(&self, node: usize) -> Row {
        self.rows.get(node).copied().unwrap_or_default()
    }

    /// The activity of an exception, or else the node itself.
    fn host(&self, node: usize) -> usize {
        match self.model.nodes.get(node).map(|node| node.shape) {
            Some(Shape::Border(host)) => host,
            _ => node,
        }
    }

    /// Gives each step a row, if it can the one of the step before it.
    fn set_rows(&mut self) {
        let nodes = self.model.nodes.iter().enumerate();
        for (place, node) in nodes {
            let row = if let Shape::Border(host) = node.shape {
                self.row(host)
            } else {
                let column = self.column(place);
                let mut before = self.model.edges.iter().filter(|edge| edge.to == place);
                let before = before.find(|edge| self.column(edge.from) < column);
                let before = before.map(|edge| self.row(edge.from));
                let wanted = before.filter(|(lane, _)| *lane == node.lane);
                let wanted = wanted.map_or(0, |(_, row)| row);
                let free = |row: &usize| !self.cells.contains_key(&((node.lane, *row), column));
                let last = self.model.nodes.len() + wanted;
                let row = (0..=last)
                    .filter(free)
                    .min_by_key(|row| row.abs_diff(wanted));
                let row = (node.lane, row.unwrap_or(last));
                self.cells.insert((row, column), place);
                row
            };
            if let Some(own) = self.rows.get_mut(place) {
                *own = row;
            }
        }
    }

    /// Takes the cells between two columns for a flow, if no other one has them. Flows to one step can
    /// share them.
    fn take(&mut self, row: Row, columns: std::ops::Range<usize>, to: usize) -> bool {
        let is_free = |column: usize| self.cells.get(&(row, column)).is_none_or(|own| *own == to);
        if !columns.clone().all(is_free) {
            return false;
        }
        for column in columns {
            self.cells.insert((row, column), to);
        }
        true
    }

    /// A new line in a gap.
    fn line(&mut self, gap: usize, left: Option<Level>, right: [Option<Level>; 2]) -> Across {
        let Some(lines) = self.lines.get_mut(gap) else {
            return Across::Gap(gap, 0);
        };
        lines.push(Turn { left, right });
        Across::Gap(gap, lines.len() - 1)
    }

    /// Whether a line can turn from one level to the other without running on another line. On each
    /// level, those that leave it have to turn before those that come into it. Two that change their
    /// levels with each other cannot do that.
    fn can_turn(&self, gap: usize, from: Level, to: Level) -> bool {
        let lines = self.lines.get(gap).map_or(&[][..], Vec::as_slice);
        let mut levels = vec![from];
        let mut place = 0;
        while let Some(level) = levels.get(place).copied() {
            let later = lines
                .iter()
                .filter(|line| line.right.contains(&Some(level)));
            let next = later.filter_map(|line| line.left);
            let next: Vec<Level> = next.filter(|next| !levels.contains(next)).collect();
            levels.extend(next);
            place += 1;
        }
        !levels.contains(&to)
    }

    /// The numbers of the lines of a gap from left to right.
    fn turns(&self, gap: usize) -> Vec<usize> {
        let lines = self.lines.get(gap).map_or(&[][..], Vec::as_slice);
        let mut left: Vec<usize> = (0..lines.len()).collect();
        let mut order = Vec::new();
        while !left.is_empty() {
            let is_next = |number: &usize| {
                let line = lines.get(*number);
                let mut before = left.iter().filter_map(|other| lines.get(*other)?.left);
                line.is_none_or(|line| !before.any(|from| line.right.contains(&Some(from))))
            };
            let next = left.iter().position(is_next).unwrap_or(0);
            order.push(left.remove(next));
        }
        order
    }

    /// Room for a label in a gap, above the middle of a row.
    fn label(&mut self, edge: &Edge<'_>, gap: usize, row: Row) -> Option<Spot> {
        let high = height(edge.label(), LABEL);
        if high == 0 {
            return None;
        }
        if let Some(labeled) = self.labeled.get_mut(gap) {
            *labeled = true;
        }
        let above = self.above.entry((row, gap)).or_insert(4);
        *above += high;
        Some(Spot::Row(gap, row, *above))
    }

    fn way(&mut self, edge: &Edge<'_>) -> Way {
        let (from, to) = (self.host(edge.from), edge.to);
        let (start, end) = (self.column(from), self.column(to));
        let (row, target) = (self.row(from), self.row(to));
        let is_border = from != edge.from;
        let (mut points, level) = if is_border {
            let corner = Across::Border(edge.from);
            let points = vec![
                (corner, Down::Bottom(from)),
                (corner, Down::Under(edge.from)),
            ];
            (points, Down::Under(edge.from))
        } else {
            (
                vec![(Across::Right(from), Down::Middle(from))],
                Down::Middle(from),
            )
        };
        let last = (Across::Left(to), Down::Middle(to));
        let gap = start + 1;
        if is_border && from == to {
            let line = self.line(
                start,
                None,
                [Some(Level::Middle(target)), Some(Level::Under(row))],
            );
            points.extend([(line, level), (line, Down::Middle(to)), last]);
            return Way {
                points,
                label: None,
            };
        }
        let leaves = if is_border {
            Level::Under(row)
        } else {
            Level::Middle(row)
        };
        let into = Level::Middle(target);
        let is_straight = !is_border && row == target;
        let can_turn = is_straight || self.can_turn(gap, leaves, into);
        if end > start && can_turn && self.take(target, gap..end, to) {
            let label = self.label(edge, gap, target);
            if !is_straight {
                let line = self.line(gap, Some(leaves), [Some(into), None]);
                points.extend([(line, level), (line, Down::Middle(to))]);
            }
            points.push(last);
            return Way { points, label };
        }
        if end > start
            && !is_border
            && self.can_turn(end, leaves, into)
            && self.take(row, gap..end, to)
        {
            let label = self.label(edge, gap, row);
            let line = self.line(end, Some(leaves), [Some(into), None]);
            points.extend([(line, level), (line, Down::Middle(to)), last]);
            return Way { points, label };
        }
        let high = height(edge.label(), LABEL);
        let lane = row.0;
        let channels = self.channels.get_mut(lane);
        let number = channels.map_or(0, |channels| {
            channels.push(high + PAD);
            channels.len() - 1
        });
        let channel = Down::Channel(lane, number);
        let (first, second) = (
            self.line(gap, Some(leaves), [None; 2]),
            self.line(end, None, [Some(into), None]),
        );
        points.extend([
            (first, level),
            (first, channel),
            (second, channel),
            (second, Down::Middle(to)),
            last,
        ]);
        if high > 0
            && let Some(labeled) = self.labeled.get_mut(gap)
        {
            *labeled = true;
        }
        let label = (high > 0).then_some(Spot::Channel(gap, lane, number));
        Way { points, label }
    }

    /// How far a node reaches above and below the middle of its row.
    fn reach(&self, place: usize, node: &Node<'_>) -> (usize, usize) {
        let half = size(self.model, place, node).1.div_ceil(2);
        let below = match node.shape {
            Shape::Task(_) => {
                let borders = borders(self.model, place).into_iter();
                borders.map(|border| self.under(border)).max().unwrap_or(0)
            },
            _ => 6 + height(node.record.text("name"), NAME),
        };
        (half, half + below)
    }

    /// How far below its activity the line of an exception goes to the side.
    fn under(&self, border: usize) -> usize {
        let all = borders(self.model, self.host(border));
        let names = all.iter().filter_map(|one| self.model.nodes.get(*one));
        let names = names.map(border_name).max().unwrap_or_default();
        let place = all.iter().position(|one| *one == border);
        names + PAD * (1 + place.unwrap_or_default())
    }
}

/// The column of each node: after all that lead to it, other than those that lead back.
fn columns(model: &Model<'_>) -> Vec<usize> {
    let number = |place: usize| {
        let node = model.nodes.get(place);
        node.map(|node| node.number.unwrap_or(usize::MAX))
    };
    let host = |place: usize| match model.nodes.get(place).map(|node| node.shape) {
        Some(Shape::Border(host)) => host,
        _ => place,
    };
    let edges = model.edges.iter().map(|edge| (host(edge.from), edge.to));
    let edges: Vec<(usize, usize)> = edges
        .filter(|(from, to)| number(*from) < number(*to))
        .collect();
    let mut columns = vec![0; model.nodes.len()];
    // The nodes are in the order of their numbers, so what leads to one is known before it
    for place in 0..model.nodes.len() {
        let before = edges.iter().filter(|(_, to)| *to == place);
        let before = before.filter_map(|(from, _)| columns.get(*from));
        let column = before.max().map_or(0, |last: &usize| last + 1);
        if let Some(own) = columns.get_mut(place) {
            *own = column;
        }
    }
    // What nothing leads to stands straight before the first step after it
    let starts = (0..model.nodes.len()).filter(|place| !edges.iter().any(|(_, to)| to == place));
    for place in starts {
        let next = edges.iter().filter(|(from, _)| *from == place);
        let next = next.filter_map(|(_, to)| columns.get(*to)).min().copied();
        if let (Some(own), Some(next)) = (columns.get_mut(place), next) {
            *own = next.saturating_sub(1);
        }
    }
    for place in 0..model.nodes.len() {
        let column = columns.get(host(place)).copied().unwrap_or_default();
        if let Some(own) = columns.get_mut(place) {
            *own = column;
        }
    }
    columns
}

/// How long the strip of a pool or a lane has to be for its name, which has two lines there.
fn strip(name: &str) -> usize {
    let mut long = LABEL;
    while height(name, long) > 2 * LINE {
        long += PAD;
    }
    long + 2 * PAD
}

/// The places of columns, gaps, rows and lanes, now that it is known what stands in them.
struct Grid {
    /// The left side and the width of each column, and the left side of each gap.
    columns: Vec<(usize, usize)>,
    gaps: Vec<usize>,
    turns: Vec<Vec<usize>>,
    middles: BTreeMap<Row, usize>,
    /// Where the lines below the rows of each lane are.
    channels: Vec<Vec<usize>>,
    lanes: Vec<Area>,
}

impl Grid {
    fn new(plan: &Plan<'_, '_>) -> Self {
        let mut grid = Self {
            columns: Vec::new(),
            gaps: Vec::new(),
            turns: (0..plan.lines.len()).map(|gap| plan.turns(gap)).collect(),
            middles: BTreeMap::new(),
            channels: Vec::new(),
            lanes: Vec::new(),
        };
        let head = if plan.model.lanes.is_empty() {
            HEAD
        } else {
            2 * HEAD
        };
        let end = grid.across(plan, LEFT + head);
        let mut y = TOP;
        for (lane, channels) in plan.channels.iter().enumerate() {
            let top = y;
            y = grid.down(plan, lane, y);
            let mut ys = Vec::new();
            for high in channels {
                y += high;
                ys.push(y);
            }
            grid.channels.push(ys);
            y += PAD;
            let name = plan.model.lanes.get(lane).map_or("", |lane| &lane.name);
            y = y.max(top + strip(name));
            if lane + 1 == plan.channels.len() {
                y = y.max(TOP + strip(plan.model.definition.text("name")));
            }
            grid.lanes.push(Area {
                x: LEFT + HEAD,
                y: top,
                width: end - LEFT - HEAD,
                height: y - top,
            });
        }
        grid
    }

    /// Sets the columns and gaps, and returns where the last gap ends.
    fn across(&mut self, plan: &Plan<'_, '_>, mut x: usize) -> usize {
        let nodes = || plan.model.nodes.iter().enumerate();
        for (gap, (lines, is_labeled)) in plan.lines.iter().zip(&plan.labeled).enumerate() {
            self.gaps.push(x);
            let label = if *is_labeled { LABEL + PAD } else { 0 };
            x += (PAD * (lines.len() + 2) + label).max(40);
            let widths = nodes().filter(|(place, _)| plan.column(*place) == gap);
            let widths = widths.map(|(place, node)| match node.shape {
                Shape::Task(_) => size(plan.model, place, node).0,
                Shape::Border(_) => 0,
                _ => NAME,
            });
            if let Some(width) = widths.max() {
                self.columns.push((x, width));
                x += width;
            }
        }
        x
    }

    /// Sets the rows of a lane from `y` on, and returns where they end.
    fn down(&mut self, plan: &Plan<'_, '_>, lane: usize, mut y: usize) -> usize {
        let rows: BTreeSet<Row> = plan
            .rows
            .iter()
            .copied()
            .filter(|row| row.0 == lane)
            .collect();
        let used = plan
            .cells
            .keys()
            .map(|(row, _)| *row)
            .filter(|row| row.0 == lane);
        let rows: BTreeSet<Row> = rows.into_iter().chain(used).collect();
        for row in rows {
            let nodes = plan.model.nodes.iter().enumerate();
            let nodes = nodes.filter(|(place, _)| plan.row(*place) == row);
            let reach: Vec<(usize, usize)> =
                nodes.map(|(place, node)| plan.reach(place, node)).collect();
            let labels = plan.above.iter().filter(|((of, _), _)| *of == row);
            let labels = labels.map(|(_, high)| *high).max().unwrap_or_default();
            let above = reach
                .iter()
                .map(|(above, _)| *above)
                .max()
                .unwrap_or_default();
            let below = reach
                .iter()
                .map(|(_, below)| *below)
                .max()
                .unwrap_or_default();
            y += above.max(labels) + 2 * PAD;
            self.middles.insert(row, y);
            y += below + PAD;
        }
        y
    }

    fn area(&self, plan: &Plan<'_, '_>, place: usize, node: &Node<'_>) -> Area {
        let (width, height) = size(plan.model, place, node);
        if let Shape::Border(host) = node.shape {
            let of = plan.model.nodes.get(host);
            let of = of.map(|of| self.area(plan, host, of)).unwrap_or_default();
            let number = borders(plan.model, host)
                .iter()
                .position(|one| *one == place);
            return Area {
                x: of.x + 4 + number.unwrap_or_default() * BORDER,
                y: of.bottom() - EVENT / 2,
                width,
                height,
            };
        }
        let column = self.columns.get(plan.column(place)).copied();
        let (x, room) = column.unwrap_or_default();
        let middle = self.middles.get(&plan.row(place)).copied();
        Area {
            x: x + (room - width) / 2,
            y: middle.unwrap_or_default().saturating_sub(height / 2),
            width,
            height,
        }
    }

    /// Where the name of a node stands, if not in it.
    fn name(node: &Node<'_>, area: Area) -> Option<Area> {
        let name = node.record.text("name");
        match node.shape {
            Shape::Task(_) => None,
            Shape::Border(_) => Some(Area {
                x: area.right() + 2,
                y: area.middle() + 6,
                width: BORDER - 42,
                height: height(name, BORDER - 42),
            }),
            _ => Some(Area {
                x: area.x + area.width / 2 - NAME / 2,
                y: area.bottom() + 6,
                width: NAME,
                height: height(name, NAME),
            }),
        }
    }

    /// Where line `number` of a gap stands. The one after the last is where a label begins.
    fn line(&self, gap: usize, number: usize) -> usize {
        let turns = self.turns.get(gap);
        let place = turns.and_then(|turns| turns.iter().position(|one| *one == number));
        let number = place.unwrap_or(number);
        self.gaps.get(gap).copied().unwrap_or_default() + PAD * (number + 1)
    }

    fn channel(&self, lane: usize, number: usize) -> usize {
        let channels = self.channels.get(lane);
        channels
            .and_then(|all| all.get(number))
            .copied()
            .unwrap_or_default()
    }
}

/// Where everything stands.
pub(super) fn layout(model: &Model<'_>) -> Layout {
    let mut plan = Plan::new(model);
    let far = |edge: &Edge<'_>| {
        let [from, to] = [plan.host(edge.from), edge.to].map(|place| plan.column(place));
        (to <= from, from.abs_diff(to))
    };
    // The short ones first, so that they are the straight ones
    let mut order: Vec<usize> = (0..model.edges.len()).collect();
    order.sort_by_key(|place| model.edges.get(*place).map(far));
    let mut ways: BTreeMap<usize, Way> = BTreeMap::new();
    for place in order {
        if let Some(edge) = model.edges.get(place) {
            ways.insert(place, plan.way(edge));
        }
    }
    let grid = Grid::new(&plan);
    let nodes = model.nodes.iter().enumerate();
    let nodes: Vec<Area> = nodes
        .map(|(place, node)| grid.area(&plan, place, node))
        .collect();
    let area = |place: usize| nodes.get(place).copied().unwrap_or_default();
    let across = |at: &Across| match *at {
        Across::Right(node) => area(node).right(),
        Across::Left(node) => area(node).x,
        Across::Border(node) => area(node).x + EVENT / 2,
        Across::Gap(gap, number) => grid.line(gap, number),
    };
    let down = |at: &Down| match *at {
        Down::Middle(node) => area(node).middle(),
        Down::Bottom(node) => area(node).bottom() + EVENT / 2,
        Down::Under(border) => area(plan.host(border)).bottom() + plan.under(border),
        Down::Channel(lane, number) => grid.channel(lane, number),
    };
    let flows = ways.iter().map(|(place, way)| {
        let points = way.points.iter().map(|(x, y)| (across(x), down(y)));
        let text = model.edges.get(*place).map_or("", Edge::label);
        let label = way.label.map(|spot| {
            let (gap, y) = match spot {
                Spot::Row(gap, row, above) => {
                    let middle = grid.middles.get(&row).copied().unwrap_or_default();
                    (gap, middle.saturating_sub(above))
                },
                Spot::Channel(gap, lane, number) => {
                    let y = grid.channel(lane, number);
                    (gap, y.saturating_sub(height(text, LABEL) + LINE / 4))
                },
            };
            let lines = plan.lines.get(gap).map_or(0, Vec::len);
            Area {
                x: grid.line(gap, lines),
                y,
                width: LABEL,
                height: height(text, LABEL),
            }
        });
        (points.collect(), label)
    });
    let flows = flows.collect();
    let names = model.nodes.iter().zip(&nodes);
    let names = names.map(|(node, area)| Grid::name(node, *area)).collect();
    let pool = Area {
        x: LEFT,
        y: TOP,
        width: grid.lanes.first().map_or(0, |lane| lane.width + HEAD),
        height: grid.lanes.last().map_or(0, |lane| lane.bottom() - TOP),
    };
    Layout {
        pool,
        lanes: if model.lanes.is_empty() {
            Vec::new()
        } else {
            grid.lanes
        },
        nodes,
        names,
        flows,
    }
}
