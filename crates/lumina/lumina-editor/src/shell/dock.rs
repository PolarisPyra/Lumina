//! The docking layout of the workspace: the chart view and the panes arranged in a tree of
//! splits and tabbed stacks, plus stacks floating over it.
//!
//! The tree is plain data. Rendering reads it; the pointer edits it through
//! [`Layout::move_item`], [`Layout::move_stack`], [`Layout::resize`] and the stack toggles; the
//! profile keeps it as the text of [`Layout::encode`]. Every edit leaves the tree normalized:
//! no empty stack and no split with fewer than two children. A drop beside a stack splits it in
//! half, and the halves split no further, so no section breaks down past two parts. The chart view is always docked, alone in its stack, and cannot be closed; its
//! stack moves only to another docked place.

// Rust guideline compliant 2026-10-09

use std::fmt::Write as _;
use std::mem;

use super::panes::PaneKind;

/// Width of the band along the workspace's edges that docks a dropped tab across the whole
/// workspace, in logical pixels.
const EDGE_BAND: f32 = 24.0;
/// Share of the workspace a tab dropped on one of its edges takes.
pub(super) const EDGE_SHARE: f32 = 0.25;
/// Share of a stack a tab dropped beside it takes.
pub(super) const SIDE_SHARE: f32 = 0.5;
/// Smallest and largest share a stack takes of the space it is inserted into.
const INSERTED_SHARE_MIN: f32 = 0.05;
const INSERTED_SHARE_MAX: f32 = 0.95;
/// Part of a stack's width or height along each of its sides where a dropped tab docks beside it;
/// a drop on the middle floats.
const SIDE_BAND: f32 = 0.3;
/// Size of a stack floated by a drop, in logical pixels.
const FLOAT_SIZE: (f32, f32) = (360.0, 280.0);
/// Offset of a floated stack's corner from the pointer, so its tab strip sits under it.
const FLOAT_GRAB: (f32, f32) = (24.0, 16.0);
const DEFAULT: &str = "row(0.3700:[0:chart],0.6300:[0:umiguri])";
const SEKAI_DEFAULT: &str = "row(0.3700:[0:chart],0.6300:[0:preview])";
#[cfg(test)]
const PREVIOUS_DEFAULT: &str = "col(0.7800:row(0.3000:[0:chart],0.4800:[0:umiguri],0.2200:[0:notes,wave]),0.2200:[0:front,proofread])";
#[cfg(test)]
const PREVIOUS_SEKAI_DEFAULT: &str =
    "row(0.3000:[0:chart],0.4800:[0:preview],0.2200:[0:inspector,library])";
const OLD_SEKAI_DEFAULT: &str =
    "col(0.7800:row(0.3000:[0:chart],0.4800:[0:preview],0.2200:[0:inspector]),0.2200:[0:library])";
#[cfg(test)]
const OLD_DEFAULT: &str =
    "col(0.7800:row(0.7800:[0:chart],0.2200:[0:notes,wave]),0.2200:[0:front,proofread])";

/// What a tab of a stack shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Item {
    /// The chart view, docked for good.
    Chart,
    /// One of the panes.
    Pane(PaneKind),
}

impl Item {
    /// Every item with its name in the profile.
    const CODES: [(Self, &'static str); 10] = [
        (Self::Chart, "chart"),
        (Self::Pane(PaneKind::Proofread), "proofread"),
        (Self::Pane(PaneKind::FrontView), "front"),
        (Self::Pane(PaneKind::Waveform), "wave"),
        (Self::Pane(PaneKind::VisibleNotes), "notes"),
        (Self::Pane(PaneKind::Overview), "overview"),
        (Self::Pane(PaneKind::Umiguri), "umiguri"),
        (Self::Pane(PaneKind::SekaiLibrary), "library"),
        (Self::Pane(PaneKind::SekaiPreview), "preview"),
        (Self::Pane(PaneKind::SekaiInspector), "inspector"),
    ];

    /// The item's name in the profile.
    fn code(self) -> &'static str {
        Self::CODES
            .iter()
            .find(|(item, _)| *item == self)
            .map_or("", |(_, code)| code)
    }

    /// The item named `code` in the profile.
    fn from_code(code: &str) -> Option<Self> {
        Self::CODES
            .iter()
            .find(|(_, name)| *name == code)
            .map(|(item, _)| *item)
    }
}

/// The direction a split lays its children out in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Axis {
    /// Side by side, left to right.
    Row,
    /// Stacked, top to bottom.
    Column,
}

/// Identity of a split or stack that lasts while the node does, but not across sessions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct NodeId(u32);

impl NodeId {
    /// The identity as a number, for element ids.
    pub(super) fn index(self) -> usize {
        self.0 as usize
    }
}

/// A rectangle in logical pixels.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub(super) struct Rectangle {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) w: f32,
    pub(super) h: f32,
}

impl Rectangle {
    /// Whether the point `(x, y)` is inside the rectangle.
    pub(super) fn contains(self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }

    /// The rectangle moved by `(delta_x, delta_y)`.
    pub(super) fn offset(self, delta_x: f32, delta_y: f32) -> Self {
        Self {
            x: self.x + delta_x,
            y: self.y + delta_y,
            ..self
        }
    }

    /// The rectangle moved, then shrunk if need be, to lie inside `bounds`.
    pub(super) fn clamped(self, bounds: Self) -> Self {
        let w = self.w.min(bounds.w);
        let h = self.h.min(bounds.h);
        let x = self.x.clamp(bounds.x, bounds.x + bounds.w - w);
        let y = self.y.clamp(bounds.y, bounds.y + bounds.h - h);
        Self { x, y, w, h }
    }
}

/// Tabs sharing one place in the layout; the active one is shown.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Stack {
    id: NodeId,
    tabs: Vec<Item>,
    active: usize,
    /// Drawn as its tab strip alone.
    collapsed: bool,
}

impl Stack {
    /// The stack's identity.
    pub(super) fn id(&self) -> NodeId {
        self.id
    }

    /// The stack's tabs, in order.
    pub(super) fn tabs(&self) -> &[Item] {
        &self.tabs
    }

    /// The tab shown.
    pub(super) fn active(&self) -> Item {
        self.tabs[self.active]
    }

    /// Whether the stack is drawn as its tab strip alone.
    pub(super) fn is_collapsed(&self) -> bool {
        self.collapsed
    }

    /// Whether this is the chart view's stack.
    pub(super) fn holds_chart(&self) -> bool {
        self.tabs.contains(&Item::Chart)
    }
}

/// Children laid out along an axis, each taking a share of the space by its weight.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Split {
    id: NodeId,
    axis: Axis,
    children: Vec<Node>,
    weights: Vec<f32>,
}

impl Split {
    /// The split's identity.
    pub(super) fn id(&self) -> NodeId {
        self.id
    }

    /// The direction the children are laid out in.
    pub(super) fn axis(&self) -> Axis {
        self.axis
    }

    /// The children with their weights, in order.
    pub(super) fn children(&self) -> impl Iterator<Item = (&Node, f32)> {
        self.children.iter().zip(self.weights.iter().copied())
    }
}

/// A node of the docked tree.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Node {
    Split(Split),
    Stack(Stack),
}

impl Node {
    /// The node's identity.
    pub(super) fn id(&self) -> NodeId {
        match self {
            Self::Split(split) => split.id,
            Self::Stack(stack) => stack.id,
        }
    }

    /// Whether the node is a collapsed stack, which keeps the size of its tab strip.
    pub(super) fn is_collapsed(&self) -> bool {
        matches!(self, Self::Stack(stack) if stack.collapsed)
    }

    /// The first stack of the subtree, depth first, that `matches`.
    fn find(&self, matches: &impl Fn(&Stack) -> bool) -> Option<&Stack> {
        match self {
            Self::Split(split) => split.children.iter().find_map(|child| child.find(matches)),
            Self::Stack(stack) => matches(stack).then_some(stack),
        }
    }

    /// Every stack of the subtree, depth first.
    fn stacks<'a>(&'a self, out: &mut Vec<&'a Stack>) {
        match self {
            Self::Split(split) => split.children.iter().for_each(|child| child.stacks(out)),
            Self::Stack(stack) => out.push(stack),
        }
    }
}

/// A stack floating over the docked tree.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Floating {
    stack: Stack,
    /// Placement relative to the workspace's corner.
    rectangle: Rectangle,
}

impl Floating {
    /// The floating stack.
    pub(super) fn stack(&self) -> &Stack {
        &self.stack
    }

    /// Placement relative to the workspace's corner.
    pub(super) fn rectangle(&self) -> Rectangle {
        self.rectangle
    }
}

/// Where a dropped tab goes relative to a stack or the workspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Zone {
    /// Into the stack, as a tab.
    Center,
    Left,
    Right,
    Top,
    Bottom,
}

impl Zone {
    /// The axis a drop on this side splits along, and whether the new node goes first.
    fn split(self) -> Option<(Axis, bool)> {
        match self {
            Self::Center => None,
            Self::Left => Some((Axis::Row, true)),
            Self::Right => Some((Axis::Row, false)),
            Self::Top => Some((Axis::Column, true)),
            Self::Bottom => Some((Axis::Column, false)),
        }
    }
}

/// Where a tab or stack is put.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Target {
    /// Into or beside a stack.
    Stack(NodeId, Zone),
    /// Along an edge of the workspace, across all of it.
    Edge(Zone),
    /// Floating at a placement relative to the workspace's corner.
    Float(Rectangle),
}

/// A stack's painted bounds, for finding where a dragged tab would drop.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Hit {
    pub(super) id: NodeId,
    pub(super) rectangle: Rectangle,
    /// The chart view's stack, which takes nothing into it.
    pub(super) chart: bool,
    /// Docked, not floating, so a drop near a side can dock beside it.
    pub(super) docked: bool,
}

/// The target under the point `(x, y)` for a tab dragged over a workspace painted at `dock` whose
/// stacks were painted at `hits`, later ones on top.
pub(super) fn target_at(
    dock: Rectangle,
    hits: &[Hit],
    moving: Option<NodeId>,
    x: f32,
    y: f32,
) -> Target {
    let hit = hits
        .iter()
        .rev()
        .find(|hit| Some(hit.id) != moving && hit.rectangle.contains(x, y));
    if let Some(hit) = hit
        && !hit.chart
        && y - hit.rectangle.y < crate::design::size::PANE_HEADER
    {
        return Target::Stack(hit.id, Zone::Center);
    }
    if dock.contains(x, y) {
        let edges = [
            (x - dock.x, Zone::Left),
            (dock.x + dock.w - x, Zone::Right),
            (y - dock.y, Zone::Top),
            (dock.y + dock.h - y, Zone::Bottom),
        ];
        if let Some(&(_, zone)) = edges
            .iter()
            .filter(|(gap, _)| *gap < EDGE_BAND)
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            return Target::Edge(zone);
        }
    }
    if let Some(hit) = hit.filter(|hit| hit.docked) {
        let (across, down) = ((x - hit.rectangle.x) / hit.rectangle.w, (y - hit.rectangle.y) / hit.rectangle.h);
        let sides = [
            (across, Zone::Left),
            (1.0 - across, Zone::Right),
            (down, Zone::Top),
            (1.0 - down, Zone::Bottom),
        ];
        if let Some(&(_, zone)) = sides
            .iter()
            .filter(|(gap, _)| *gap < SIDE_BAND)
            .min_by(|a, b| a.0.total_cmp(&b.0))
        {
            return Target::Stack(hit.id, zone);
        }
    }
    let rectangle = Rectangle {
        x: x - dock.x - FLOAT_GRAB.0,
        y: y - dock.y - FLOAT_GRAB.1,
        w: FLOAT_SIZE.0,
        h: FLOAT_SIZE.1,
    };
    Target::Float(rectangle.clamped(Rectangle {
        x: 0.0,
        y: 0.0,
        w: dock.w,
        h: dock.h,
    }))
}

/// The share of the space a stack dropped on `target` takes: the chart view's stack keeps the
/// larger part and leaves the pane it docks beside, or the edge it goes along, the smaller.
pub(super) fn drop_share(target: Target, chart: bool) -> f32 {
    let share = if matches!(target, Target::Edge(_)) {
        EDGE_SHARE
    } else {
        SIDE_SHARE
    };
    if chart { 1.0 - share } else { share }
}

/// The area a drop on `target` taking `share` would fill, in the coordinates of `dock` and
/// `hits`.
pub(super) fn preview(dock: Rectangle, hits: &[Hit], target: Target, share: f32) -> Option<Rectangle> {
    let part = |r: Rectangle, zone: Zone, share: f32| match zone {
        Zone::Center => Rectangle {
            h: r.h.min(crate::design::size::PANE_HEADER),
            ..r
        },
        Zone::Left => Rectangle {
            w: r.w * share,
            ..r
        },
        Zone::Right => Rectangle {
            x: r.x + r.w * (1.0 - share),
            w: r.w * share,
            ..r
        },
        Zone::Top => Rectangle {
            h: r.h * share,
            ..r
        },
        Zone::Bottom => Rectangle {
            y: r.y + r.h * (1.0 - share),
            h: r.h * share,
            ..r
        },
    };
    match target {
        Target::Stack(id, zone) => hits
            .iter()
            .find(|hit| hit.id == id)
            .map(|hit| part(hit.rectangle, zone, share)),
        Target::Edge(zone) => Some(part(dock, zone, share)),
        Target::Float(rectangle) => Some(rectangle.offset(dock.x, dock.y)),
    }
}

/// The docking layout: the docked tree and the floating stacks over it, bottom first.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Layout {
    root: Node,
    floating: Vec<Floating>,
    next: u32,
}

impl Default for Layout {
    /// The workspace of a new profile, [`DEFAULT`].
    fn default() -> Self {
        Self::decode(DEFAULT).expect("the default layout is well formed")
    }
}

impl Layout {
    /// The workspace of the Project SEKAI editor in a new profile, [`SEKAI_DEFAULT`].
    pub(super) fn sekai() -> Self {
        Self::decode(SEKAI_DEFAULT).expect("the Project SEKAI layout is well formed")
    }

    pub(super) fn restore_pair(chunithm: &str, sekai: &str) -> (Self, Self) {
        let main = Self::decode(chunithm)
            .filter(|layout| !layout.is_legacy_default())
            .unwrap_or_default();
        let saved = Self::decode(sekai).filter(|layout| !layout.is_legacy_sekai_default());
        let migrate = saved.as_ref().is_none_or(Self::legacy_preview);
        let mut other = saved
            .filter(|layout| !layout.legacy_preview())
            .unwrap_or_else(Self::sekai);
        if migrate {
            other.follow_playfield(&main);
        }
        (main, other)
    }

    fn is_legacy_default(&self) -> bool {
        if !self.floating.is_empty() {
            return false;
        }
        let Node::Split(column) = &self.root else {
            return false;
        };
        let [Node::Split(row), Node::Stack(bottom)] = column.children.as_slice() else {
            return false;
        };
        if column.axis != Axis::Column
            || row.axis != Axis::Row
            || !weights_match(&column.weights, &[0.78, 0.22])
            || !stack_pair(
                bottom,
                Item::Pane(PaneKind::FrontView),
                Item::Pane(PaneKind::Proofread),
            )
        {
            return false;
        }
        let notes = Item::Pane(PaneKind::VisibleNotes);
        let wave = Item::Pane(PaneKind::Waveform);
        match row.children.as_slice() {
            [Node::Stack(chart), Node::Stack(playfield), Node::Stack(tools)] => {
                weights_match(&row.weights, &[0.30, 0.48, 0.22])
                    && chart.holds_chart()
                    && !playfield.collapsed
                    && playfield.tabs == [Item::Pane(PaneKind::Umiguri)]
                    && stack_pair(tools, notes, wave)
            }
            [Node::Stack(chart), Node::Stack(tools)] => {
                weights_match(&row.weights, &[0.78, 0.22])
                    && chart.holds_chart()
                    && stack_pair(tools, notes, wave)
            }
            _ => false,
        }
    }

    fn is_legacy_sekai_default(&self) -> bool {
        if !self.floating.is_empty() {
            return false;
        }
        if self.encode() == OLD_SEKAI_DEFAULT {
            return true;
        }
        let Node::Split(row) = &self.root else {
            return false;
        };
        let [Node::Stack(chart), Node::Stack(preview), Node::Stack(tools)] =
            row.children.as_slice()
        else {
            return false;
        };
        row.axis == Axis::Row
            && weights_match(&row.weights, &[0.30, 0.48, 0.22])
            && chart.holds_chart()
            && !preview.collapsed
            && preview.tabs == [Item::Pane(PaneKind::SekaiPreview)]
            && stack_pair(
                tools,
                Item::Pane(PaneKind::SekaiInspector),
                Item::Pane(PaneKind::SekaiLibrary),
            )
    }

    fn legacy_preview(&self) -> bool {
        let Node::Split(column) = &self.root else {
            return false;
        };
        let [Node::Split(row), Node::Stack(bottom)] = column.children.as_slice() else {
            return false;
        };
        let [Node::Stack(chart), Node::Stack(tools)] = row.children.as_slice() else {
            return false;
        };
        self.floating.is_empty()
            && column.axis == Axis::Column
            && row.axis == Axis::Row
            && chart.holds_chart()
            && !bottom.collapsed
            && !tools.collapsed
            && tools.active == 0
            && bottom.tabs == [Item::Pane(PaneKind::SekaiPreview)]
            && tools.tabs
                == [
                    Item::Pane(PaneKind::SekaiInspector),
                    Item::Pane(PaneKind::SekaiLibrary),
                ]
    }

    pub(super) fn follow_playfield(&mut self, source: &Self) {
        fn columns(layout: &Layout) -> Option<&Split> {
            let Node::Split(root) = &layout.root else {
                return None;
            };
            let row = match (root.axis, root.children.as_slice()) {
                (Axis::Column, [Node::Split(row), Node::Stack(_)]) => row,
                (Axis::Row, _) => root,
                _ => return None,
            };
            let ([Node::Stack(chart), Node::Stack(field)]
            | [Node::Stack(chart), Node::Stack(field), Node::Stack(_)]) = row.children.as_slice()
            else {
                return None;
            };
            (row.axis == Axis::Row
                && chart.holds_chart()
                && matches!(
                    field.active(),
                    Item::Pane(PaneKind::Umiguri | PaneKind::SekaiPreview)
                ))
            .then_some(row)
        }
        if let (Some(from), Some(id)) = (columns(source), columns(self).map(|row| row.id))
            && let Some(target) = split_mut(&mut self.root, id)
            && from.weights.len() == target.weights.len()
        {
            target.weights.clone_from(&from.weights);
        }
    }

    /// The docked tree.
    pub(super) fn root(&self) -> &Node {
        &self.root
    }

    /// The floating stacks, bottom first.
    pub(super) fn floating(&self) -> &[Floating] {
        &self.floating
    }

    /// The chart view's stack.
    pub(super) fn chart_stack(&self) -> NodeId {
        self.stack_of(Item::Chart).map_or(self.root.id(), Stack::id)
    }

    /// The stack `item` is a tab of, docked or floating.
    pub(super) fn stack_of(&self, item: Item) -> Option<&Stack> {
        self.find(&|stack| stack.tabs.contains(&item))
    }

    /// The stack `id`, docked or floating.
    pub(super) fn stack(&self, id: NodeId) -> Option<&Stack> {
        self.find(&|stack| stack.id == id)
    }

    /// The first stack, docked then floating, that `matches`.
    fn find(&self, matches: &impl Fn(&Stack) -> bool) -> Option<&Stack> {
        self.root.find(matches).or_else(|| {
            self.floating
                .iter()
                .map(|floating| &floating.stack)
                .find(|stack| matches(stack))
        })
    }

    /// Whether `item` is in the layout.
    pub(super) fn contains(&self, item: Item) -> bool {
        self.stack_of(item).is_some()
    }

    /// Whether `item` is drawn: the active tab of a stack that is not collapsed.
    pub(super) fn is_visible(&self, item: Item) -> bool {
        self.stack_of(item)
            .is_some_and(|stack| !stack.collapsed && stack.active() == item)
    }

    /// Brings the Waveform pane to the front of the stack holding it, the tab the window opens
    /// on; a collapsed stack stays collapsed.
    pub(super) fn show_waveform_tab(&mut self) {
        let wave = Item::Pane(PaneKind::Waveform);
        let Some(id) = self.stack_of(wave).map(Stack::id) else {
            return;
        };
        if let Some(stack) = self.stack_mut(id)
            && let Some(index) = stack.tabs.iter().position(|&tab| tab == wave)
        {
            stack.active = index;
        }
    }

    /// Shows the tab at `index` of the stack `id`, expanding the stack.
    pub(super) fn activate(&mut self, id: NodeId, index: usize) {
        if let Some(stack) = self.stack_mut(id)
            && index < stack.tabs.len()
        {
            stack.active = index;
            stack.collapsed = false;
        }
    }

    /// Collapses the stack `id` to its tab strip, or expands it.
    pub(super) fn toggle_collapsed(&mut self, id: NodeId) {
        if let Some(stack) = self.stack_mut(id)
            && !stack.holds_chart()
        {
            stack.collapsed ^= true;
        }
    }

    /// Shows `item`: its tab is activated if it is in the layout, else it is put at `home`.
    pub(super) fn show(&mut self, item: Item, home: Target, share: f32) {
        if let Some((id, index)) = self
            .stack_of(item)
            .map(|stack| (stack.id, stack.tabs.iter().position(|tab| *tab == item)))
        {
            self.activate(id, index.unwrap_or(0));
            return;
        }
        let stack = self.new_stack(vec![item]);
        self.insert(stack, home, share);
    }

    /// Takes `item` out of the layout; `false` for the chart view or an item not in it.
    pub(super) fn remove(&mut self, item: Item) -> bool {
        if item == Item::Chart || !self.contains(item) {
            return false;
        }
        self.take(item);
        true
    }

    /// Whether `item` can move to `target`: the chart view never moves, nothing joins the chart
    /// view's stack, a stack's only tab dropped on its own stack stays, and only a whole section
    /// takes a tab beside it.
    pub(super) fn can_move_item(&self, item: Item, target: Target) -> bool {
        let Some(from) = self.stack_of(item) else {
            return false;
        };
        let onto_itself = matches!(target, Target::Stack(id, zone)
            if id == from.id && (zone == Zone::Center || from.tabs.len() == 1));
        item != Item::Chart && !onto_itself && self.accepts_without(&[item], target)
    }

    /// Moves `item` to `target`, taking `share` of the space when it docks beside something;
    /// `false` and no change when [`Self::can_move_item`] refuses it.
    pub(super) fn move_item(&mut self, item: Item, target: Target, share: f32) -> bool {
        if !self.can_move_item(item, target) {
            return false;
        }
        self.take(item);
        let stack = self.new_stack(vec![item]);
        self.insert(stack, target, share);
        true
    }

    /// Whether the stack `id` can move to `target`.
    ///
    /// A pane's stack goes wherever a tab can, except onto itself. The chart view's stack only
    /// docks: beside another docked stack or along an edge of the workspace, never into a stack
    /// or out to float, and only while another stack is docked for it to change places with.
    pub(super) fn can_move_stack(&self, id: NodeId, target: Target) -> bool {
        let Some(stack) = self.stack(id) else {
            return false;
        };
        if matches!(target, Target::Stack(to, _) if to == id) {
            return false;
        }
        let chart_docks = match target {
            Target::Stack(_, zone) | Target::Edge(zone) => zone != Zone::Center,
            Target::Float(_) => false,
        };
        let alone = matches!(self.root, Node::Stack(_));
        (!stack.holds_chart() || (chart_docks && !alone))
            && self.accepts_without(&stack.tabs, target)
    }

    /// Whether the docked stack `id` is a whole section, which a drop beside it splits in half:
    /// the whole workspace, a part of the top split or a part of a split of three or more. The
    /// two halves of a split section split no further.
    pub(super) fn splits(&self, id: NodeId) -> bool {
        let mut path = Vec::new();
        if !path_to(&self.root, id, &mut path) {
            return false;
        }
        match path.split_last() {
            None | Some((_, [])) => true,
            Some((_, parent)) => {
                !matches!(at(&self.root, parent), Node::Split(split) if split.children.len() == 2)
            }
        }
    }

    /// Moves the whole stack `id` to `target`, keeping its tabs and the one shown; `false` and no
    /// change when [`Self::can_move_stack`] refuses it.
    pub(super) fn move_stack(&mut self, id: NodeId, target: Target, share: f32) -> bool {
        if !self.can_move_stack(id, target) {
            return false;
        }
        let Some(stack) = self.stack(id).cloned() else {
            return false;
        };
        for &tab in &stack.tabs {
            self.take(tab);
        }
        let moved = Stack {
            id: self.mint(),
            collapsed: false,
            ..stack
        };
        self.insert(moved, target, share);
        true
    }

    /// Sets the children `index` and `index + 1` of the split `id` so the first takes `ratio` of
    /// the space the two share.
    pub(super) fn resize(&mut self, id: NodeId, index: usize, ratio: f32) {
        if let Some(split) = split_mut(&mut self.root, id)
            && index + 1 < split.weights.len()
        {
            let total = split.weights[index] + split.weights[index + 1];
            let ratio = ratio.clamp(0.0, 1.0);
            split.weights[index] = total * ratio;
            split.weights[index + 1] = total * (1.0 - ratio);
        }
    }

    /// Places the floating stack `id` at `rectangle`.
    pub(super) fn place_floating(&mut self, id: NodeId, rectangle: Rectangle) {
        if let Some(floating) = self
            .floating
            .iter_mut()
            .find(|floating| floating.stack.id == id)
        {
            floating.rectangle = rectangle;
        }
    }

    /// Raises the floating stack `id` above the others.
    pub(super) fn raise(&mut self, id: NodeId) {
        if let Some(index) = self
            .floating
            .iter()
            .position(|floating| floating.stack.id == id)
            && index + 1 < self.floating.len()
        {
            let floating = self.floating.remove(index);
            self.floating.push(floating);
        }
    }

    /// The layout as one line of text for the profile; [`Self::decode`] reads it back.
    pub(super) fn encode(&self) -> String {
        let mut text = String::new();
        encode_node(&self.root, &mut text);
        for floating in &self.floating {
            let Rectangle { x, y, w, h } = floating.rectangle;
            write!(text, ";float({x:.0},{y:.0},{w:.0},{h:.0})")
                .expect("writing to a String cannot fail");
            encode_stack(&floating.stack, &mut text);
        }
        text
    }

    /// The layout `text` from [`Self::encode`] describes, or `None` if it is malformed or breaks
    /// the layout's rules: the chart view docked exactly once and alone in its stack, and no
    /// pane twice.
    pub(super) fn decode(text: &str) -> Option<Self> {
        let mut layout = Self {
            root: Node::Stack(Stack {
                id: NodeId(0),
                tabs: Vec::new(),
                active: 0,
                collapsed: false,
            }),
            floating: Vec::new(),
            next: 0,
        };
        let mut parser = Parser {
            text: text.as_bytes(),
            at: 0,
        };
        layout.root = parser.node(&mut layout)?;
        while parser.eat(b';') {
            parser.word().filter(|word| *word == "float")?;
            parser.expect(b'(')?;
            let x = parser.number()?;
            parser.expect(b',')?;
            let y = parser.number()?;
            parser.expect(b',')?;
            let w = parser.number()?;
            parser.expect(b',')?;
            let h = parser.number()?;
            parser.expect(b')')?;
            parser.expect(b'[')?;
            let stack = parser.stack(&mut layout)?;
            if !(w > 0.0 && h > 0.0) {
                return None;
            }
            layout.floating.push(Floating {
                stack,
                rectangle: Rectangle { x, y, w, h },
            });
        }
        if parser.at != parser.text.len() {
            return None;
        }
        let mut docked = Vec::new();
        layout.root.stacks(&mut docked);
        let chart_stacks = docked.iter().filter(|stack| stack.holds_chart()).count();
        let mut items: Vec<Item> = docked
            .iter()
            .flat_map(|stack| stack.tabs.iter().copied())
            .collect();
        items.extend(
            layout
                .floating
                .iter()
                .flat_map(|floating| floating.stack.tabs.iter().copied()),
        );
        let chart_alone = docked
            .iter()
            .all(|stack| !stack.holds_chart() || stack.tabs.len() == 1);
        let count = items.len();
        items.sort_by_key(|item| Item::CODES.iter().position(|(code, _)| code == item));
        items.dedup();
        if chart_stacks != 1
            || !chart_alone
            || items.len() != count
            || !items.contains(&Item::Chart)
        {
            return None;
        }
        layout.normalize();
        Some(layout)
    }

    /// A fresh identity.
    fn mint(&mut self) -> NodeId {
        let id = NodeId(self.next);
        self.next += 1;
        id
    }

    /// A new stack of `tabs`, the first shown.
    fn new_stack(&mut self, tabs: Vec<Item>) -> Stack {
        Stack {
            id: self.mint(),
            tabs,
            active: 0,
            collapsed: false,
        }
    }

    /// The stack `id`, docked or floating, to change.
    fn stack_mut(&mut self, id: NodeId) -> Option<&mut Stack> {
        if let Some(stack) = stack_mut(&mut self.root, id) {
            return Some(stack);
        }
        self.floating
            .iter_mut()
            .map(|floating| &mut floating.stack)
            .find(|stack| stack.id == id)
    }

    /// Whether `target` can take a tab once `tabs` have left their stacks.
    fn accepts_without(&self, tabs: &[Item], target: Target) -> bool {
        let mut rest = self.clone();
        for &tab in tabs {
            rest.take(tab);
        }
        rest.accepts(target)
    }

    /// Whether `target` can take a tab: it names a stack in the layout other than the chart
    /// view's, or a side of a docked stack that [`Self::splits`], or a side of the workspace.
    fn accepts(&self, target: Target) -> bool {
        match target {
            Target::Stack(id, zone) => self.stack(id).is_some_and(|stack| {
                if zone == Zone::Center {
                    !stack.holds_chart()
                } else {
                    self.splits(id)
                }
            }),
            Target::Edge(zone) => zone != Zone::Center,
            Target::Float(rectangle) => rectangle.w > 0.0 && rectangle.h > 0.0,
        }
    }

    /// Takes `item` out of its stack and normalizes.
    fn take(&mut self, item: Item) {
        take(&mut self.root, item);
        for floating in &mut self.floating {
            remove_tab(&mut floating.stack, item);
        }
        self.floating
            .retain(|floating| !floating.stack.tabs.is_empty());
        self.normalize();
    }

    /// Puts `stack` at `target` and normalizes; a target `accepts` refused is ignored.
    fn insert(&mut self, stack: Stack, target: Target, share: f32) {
        let share = share.clamp(INSERTED_SHARE_MIN, INSERTED_SHARE_MAX);
        match target {
            Target::Stack(id, zone) => match zone.split() {
                None => {
                    if let Some(into) = self.stack_mut(id) {
                        into.active = into.tabs.len() + stack.active;
                        into.tabs.extend(stack.tabs);
                        into.collapsed = false;
                    }
                }
                Some((axis, before)) => {
                    let mut path = Vec::new();
                    if !path_to(&self.root, id, &mut path) {
                        return;
                    }
                    let split_id = self.mint();
                    wrap(
                        at_mut(&mut self.root, &path),
                        Node::Stack(stack),
                        split_id,
                        axis,
                        before,
                        share,
                    );
                }
            },
            Target::Edge(zone) => {
                let Some((axis, before)) = zone.split() else {
                    return;
                };
                let split_id = self.mint();
                let node = Node::Stack(stack);
                match &mut self.root {
                    Node::Split(root) if root.axis == axis => {
                        let weight = root.weights.iter().sum::<f32>() * share / (1.0 - share);
                        let at = if before { 0 } else { root.children.len() };
                        root.children.insert(at, node);
                        root.weights.insert(at, weight);
                    }
                    root => wrap(root, node, split_id, axis, before, share),
                }
            }
            Target::Float(rectangle) => self.floating.push(Floating { stack, rectangle }),
        }
        self.normalize();
    }

    /// Restores the tree's rules after an edit.
    fn normalize(&mut self) {
        let root = mem::replace(
            &mut self.root,
            Node::Stack(Stack {
                id: NodeId(0),
                tabs: Vec::new(),
                active: 0,
                collapsed: false,
            }),
        );
        self.root = normalize(root).expect("the chart view is always docked");
    }
}

/// Wraps `slot` in a new split `id` along `axis` with `node`, which goes first if `before` and
/// takes `share`.
fn wrap(slot: &mut Node, node: Node, id: NodeId, axis: Axis, before: bool, share: f32) {
    let old = mem::replace(
        slot,
        Node::Stack(Stack {
            id,
            tabs: Vec::new(),
            active: 0,
            collapsed: false,
        }),
    );
    let (children, weights) = if before {
        (vec![node, old], vec![share, 1.0 - share])
    } else {
        (vec![old, node], vec![1.0 - share, share])
    };
    *slot = Node::Split(Split {
        id,
        axis,
        children,
        weights,
    });
}

/// The subtree with empty stacks dropped and lone children lifted into their parent's place;
/// `None` if nothing is left.
fn normalize(node: Node) -> Option<Node> {
    match node {
        Node::Stack(mut stack) => {
            if stack.tabs.is_empty() {
                return None;
            }
            stack.active = stack.active.min(stack.tabs.len() - 1);
            stack.collapsed &= !stack.holds_chart();
            Some(Node::Stack(stack))
        }
        Node::Split(Split {
            id,
            axis,
            children,
            weights,
        }) => {
            let mut kept = Vec::with_capacity(children.len());
            let mut kept_weights = Vec::with_capacity(children.len());
            for (child, weight) in children.into_iter().zip(weights) {
                if let Some(child) = normalize(child) {
                    kept.push(child);
                    kept_weights.push(weight);
                }
            }
            match kept.len() {
                0 => None,
                1 => kept.pop(),
                _ => Some(Node::Split(Split {
                    id,
                    axis,
                    children: kept,
                    weights: kept_weights,
                })),
            }
        }
    }
}

/// Takes `item` out of every stack of the subtree.
fn take(node: &mut Node, item: Item) {
    match node {
        Node::Split(split) => split
            .children
            .iter_mut()
            .for_each(|child| take(child, item)),
        Node::Stack(stack) => remove_tab(stack, item),
    }
}

/// Takes `item` out of `stack`'s tabs, keeping the same tab shown where it can.
fn remove_tab(stack: &mut Stack, item: Item) {
    if let Some(index) = stack.tabs.iter().position(|tab| *tab == item) {
        stack.tabs.remove(index);
        if index < stack.active || stack.active >= stack.tabs.len() {
            stack.active = stack.active.saturating_sub(1);
        }
    }
}

/// Appends the indices from `node` down to the node `id` to `path`; `false` if it is not in the
/// subtree.
fn path_to(node: &Node, id: NodeId, path: &mut Vec<usize>) -> bool {
    if node.id() == id {
        return true;
    }
    if let Node::Split(split) = node {
        for (index, child) in split.children.iter().enumerate() {
            path.push(index);
            if path_to(child, id, path) {
                return true;
            }
            path.pop();
        }
    }
    false
}

/// The node at `path` below `node`.
fn at<'a>(node: &'a Node, path: &[usize]) -> &'a Node {
    match (node, path.split_first()) {
        (Node::Split(split), Some((&index, rest))) => at(&split.children[index], rest),
        (node, _) => node,
    }
}

/// The node at `path` below `node`, to change.
fn at_mut<'a>(node: &'a mut Node, path: &[usize]) -> &'a mut Node {
    match (node, path.split_first()) {
        (Node::Split(split), Some((&index, rest))) => at_mut(&mut split.children[index], rest),
        (node, _) => node,
    }
}

/// The split `id` in the subtree.
fn split_mut(node: &mut Node, id: NodeId) -> Option<&mut Split> {
    match node {
        Node::Split(split) => {
            if split.id == id {
                return Some(split);
            }
            split
                .children
                .iter_mut()
                .find_map(|child| split_mut(child, id))
        }
        Node::Stack(_) => None,
    }
}

/// The stack `id` in the subtree.
fn stack_mut(node: &mut Node, id: NodeId) -> Option<&mut Stack> {
    match node {
        Node::Split(split) => split
            .children
            .iter_mut()
            .find_map(|child| stack_mut(child, id)),
        Node::Stack(stack) => (stack.id == id).then_some(stack),
    }
}

/// Whether `stack` is expanded and holds exactly `a` and `b` in either order.
fn stack_pair(stack: &Stack, a: Item, b: Item) -> bool {
    !stack.collapsed && (stack.tabs == [a, b] || stack.tabs == [b, a])
}

/// Whether `weights` match `expected` within encoding tolerance.
fn weights_match(weights: &[f32], expected: &[f32]) -> bool {
    weights.len() == expected.len()
        && weights
            .iter()
            .zip(expected)
            .all(|(weight, target)| (weight - target).abs() < 1e-3)
}

/// Writes `node` in the profile's form: `row(w:node,...)`, `col(w:node,...)` or a stack.
fn encode_node(node: &Node, text: &mut String) {
    match node {
        Node::Split(split) => {
            text.push_str(if split.axis == Axis::Row {
                "row("
            } else {
                "col("
            });
            for (index, (child, weight)) in split.children().enumerate() {
                if index > 0 {
                    text.push(',');
                }
                write!(text, "{weight:.4}:").expect("writing to a String cannot fail");
                encode_node(child, text);
            }
            text.push(')');
        }
        Node::Stack(stack) => encode_stack(stack, text),
    }
}

/// Writes `stack` as `[active:tab,...]`, with `c` after the index while it is collapsed.
fn encode_stack(stack: &Stack, text: &mut String) {
    write!(
        text,
        "[{}{}:",
        stack.active,
        if stack.collapsed { "c" } else { "" }
    )
    .expect("writing to a String cannot fail");
    for (index, tab) in stack.tabs.iter().enumerate() {
        if index > 0 {
            text.push(',');
        }
        text.push_str(tab.code());
    }
    text.push(']');
}

/// A reader of the text [`Layout::encode`] writes.
struct Parser<'a> {
    text: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    /// Skips `byte` if it is next.
    fn eat(&mut self, byte: u8) -> bool {
        let next = self.text.get(self.at) == Some(&byte);
        self.at += usize::from(next);
        next
    }

    /// Skips `byte`, which must be next.
    fn expect(&mut self, byte: u8) -> Option<()> {
        self.eat(byte).then_some(())
    }

    /// The run of lowercase letters next.
    fn word(&mut self) -> Option<&str> {
        let start = self.at;
        while self.text.get(self.at).is_some_and(u8::is_ascii_lowercase) {
            self.at += 1;
        }
        (self.at > start)
            .then(|| std::str::from_utf8(&self.text[start..self.at]).ok())
            .flatten()
    }

    /// The finite decimal number next.
    fn number(&mut self) -> Option<f32> {
        let start = self.at;
        while self
            .text
            .get(self.at)
            .is_some_and(|b| b.is_ascii_digit() || *b == b'.' || *b == b'-')
        {
            self.at += 1;
        }
        std::str::from_utf8(&self.text[start..self.at])
            .ok()?
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite())
    }

    /// The node next.
    fn node(&mut self, layout: &mut Layout) -> Option<Node> {
        if self.eat(b'[') {
            return self.stack(layout).map(Node::Stack);
        }
        let axis = match self.word()? {
            "row" => Axis::Row,
            "col" => Axis::Column,
            _ => return None,
        };
        self.expect(b'(')?;
        let id = layout.mint();
        let (mut children, mut weights) = (Vec::new(), Vec::new());
        loop {
            let weight = self.number().filter(|weight| *weight > 0.0)?;
            self.expect(b':')?;
            children.push(self.node(layout)?);
            weights.push(weight);
            if !self.eat(b',') {
                break;
            }
        }
        self.expect(b')')?;
        Some(Node::Split(Split {
            id,
            axis,
            children,
            weights,
        }))
    }

    /// The stack next, after its opening bracket.
    fn stack(&mut self, layout: &mut Layout) -> Option<Stack> {
        let active = self.number().filter(|n| n.fract() == 0.0 && *n >= 0.0)?;
        let collapsed = self.eat(b'c');
        self.expect(b':')?;
        let mut tabs = Vec::new();
        loop {
            tabs.push(Item::from_code(self.word()?)?);
            if !self.eat(b',') {
                break;
            }
        }
        self.expect(b']')?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a whole, non-negative tab index"
        )]
        let active = active as usize;
        if active >= tabs.len() {
            return None;
        }
        Some(Stack {
            id: layout.mint(),
            tabs,
            active,
            collapsed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WAVE: Item = Item::Pane(PaneKind::Waveform);
    const NOTES: Item = Item::Pane(PaneKind::VisibleNotes);
    const PROOF: Item = Item::Pane(PaneKind::Proofread);

    /// A layout with the waveform right of the chart view and Proofread along the bottom.
    fn docked() -> Layout {
        let mut layout = Layout::decode("[0:chart]").expect("the chart view alone is a layout");
        let chart = layout.chart_stack();
        layout.show(WAVE, Target::Stack(chart, Zone::Right), 0.25);
        layout.show(PROOF, Target::Edge(Zone::Bottom), 0.25);
        layout
    }

    #[test]
    fn the_waveform_tab_comes_to_the_front_of_its_stack() {
        let mut layout = Layout::decode("row(0.7500:[0:chart],0.2500:[1c:wave,notes])").unwrap();
        layout.show_waveform_tab();
        let stack = layout.stack_of(WAVE).unwrap();
        assert_eq!(stack.active(), WAVE);
        assert!(stack.is_collapsed());
        let mut without = Layout::decode("row(0.7500:[0:chart],0.2500:[0:notes])").unwrap();
        without.show_waveform_tab();
        assert_eq!(without.stack_of(NOTES).map(Stack::active), Some(NOTES));
    }

    #[test]
    fn default_layout_docks_the_panes_around_the_chart_view() {
        let layout = Layout::default();
        assert_eq!(layout.encode(), DEFAULT);
        assert!(layout.is_visible(Item::Chart));
        assert!(layout.is_visible(Item::Pane(PaneKind::Umiguri)));
        for item in [NOTES, WAVE, PROOF, Item::Pane(PaneKind::FrontView)] {
            assert!(!layout.contains(item));
        }
        assert_eq!(
            Layout::restore_pair(PREVIOUS_DEFAULT, PREVIOUS_SEKAI_DEFAULT),
            (Layout::default(), Layout::sekai())
        );
        for saved in [
            OLD_DEFAULT,
            "col(0.7800:row(0.3000:[0:chart],0.4800:[0:umiguri],0.2200:[0:wave,notes]),0.2200:[0:front,proofread])",
            "col(0.7800:row(0.3000:[0:chart],0.4800:[0:umiguri],0.2200:[1:notes,wave]),0.2200:[1:proofread,front])",
            "col(0.7800:row(0.7800:[0:chart],0.2200:[1:wave,notes]),0.2200:[1:front,proofread])",
        ] {
            assert_eq!(
                Layout::restore_pair(saved, PREVIOUS_SEKAI_DEFAULT).0,
                Layout::default(),
                "{saved}"
            );
        }
        assert_eq!(
            Layout::restore_pair(
                DEFAULT,
                "row(0.3000:[0:chart],0.4800:[0:preview],0.2200:[1:library,inspector])",
            )
            .1,
            Layout::sekai()
        );
        let custom =
            "col(0.7000:row(0.3000:[0:chart],0.4800:[0:umiguri],0.2200:[0:wave,notes]),0.3000:[0:front,proofread])";
        assert_eq!(Layout::restore_pair(custom, SEKAI_DEFAULT).0.encode(), custom);
    }

    #[test]
    fn sekai_layout_docks_its_panes_around_the_timeline() {
        let layout = Layout::sekai();
        assert_eq!(layout.encode(), SEKAI_DEFAULT);
        assert!(layout.is_visible(Item::Chart));
        assert!(layout.is_visible(Item::Pane(PaneKind::SekaiPreview)));
        assert!(!layout.contains(Item::Pane(PaneKind::SekaiInspector)));
        assert!(!layout.contains(Item::Pane(PaneKind::SekaiLibrary)));
        assert_eq!(Layout::restore_pair(DEFAULT, OLD_SEKAI_DEFAULT).1, layout);
        assert!(!layout.contains(NOTES) && !layout.contains(PROOF));
    }

    #[test]
    fn floating_library_joins_inspector_even_at_the_top_edge() {
        let mut layout = Layout::decode(PREVIOUS_SEKAI_DEFAULT).unwrap();
        let library = Item::Pane(PaneKind::SekaiLibrary);
        let inspector = Item::Pane(PaneKind::SekaiInspector);
        let group = layout.stack_of(inspector).unwrap().id();
        let dock = Rectangle {
            x: 8.0,
            y: 120.0,
            w: 1000.0,
            h: 640.0,
        };
        let header = Hit {
            id: group,
            rectangle: Rectangle {
                x: 800.0,
                w: 208.0,
                ..dock
            },
            chart: false,
            docked: true,
        };
        let outside = target_at(dock, &[header], None, 500.0, 300.0);
        assert!(layout.move_item(library, outside, SIDE_SHARE));
        let floating = layout.stack_of(library).unwrap().id();
        let overlay = Hit {
            id: floating,
            docked: false,
            ..header
        };
        let target = target_at(dock, &[header, overlay], Some(floating), 1000.0, 128.0);
        assert_eq!(target, Target::Stack(group, Zone::Center));
        assert!(layout.move_stack(floating, target, SIDE_SHARE));
        assert_eq!(layout.floating().len(), 0);
        assert!(layout.is_visible(library));
        layout.activate(group, 0);
        assert!(layout.is_visible(inspector));
        assert_eq!(layout.stack_of(library).unwrap().id(), group);
    }

    #[test]
    fn playfields_follow_splits_without_replacing_tabs() {
        let custom =
            "col(0.6700:row(0.7800:[0:chart],0.2200:[1:inspector,library]),0.3300:[0:preview])";
        assert_eq!(Layout::restore_pair(DEFAULT, custom).1.encode(), custom);
        let (mut main, mut other) = Layout::restore_pair(
            DEFAULT,
            "col(0.67:row(0.78:[0:chart],0.22:[0:inspector,library]),0.33:[0:preview])",
        );
        assert_eq!(other.encode(), SEKAI_DEFAULT);
        other.resize(other.root.id(), 0, 0.5);
        main.follow_playfield(&other);
        assert!(main.encode().starts_with("row(0.5000:"));
        other.follow_playfield(&main);
        assert!(other.encode().starts_with("row(0.5000:"));
        other.show(
            Item::Pane(PaneKind::SekaiLibrary),
            Target::Edge(Zone::Bottom),
            SIDE_SHARE,
        );
        let custom = other.clone();
        other.follow_playfield(&main);
        assert_eq!(other, custom);
    }

    #[test]
    fn showing_panes_docks_them_at_their_home() {
        let layout = docked();
        assert_eq!(
            layout.encode(),
            "col(0.7500:row(0.7500:[0:chart],0.2500:[0:wave]),0.2500:[0:proofread])"
        );
        assert!(layout.is_visible(WAVE) && layout.is_visible(PROOF) && !layout.contains(NOTES));
    }

    #[test]
    fn showing_a_pane_already_in_a_stack_brings_its_tab_forward() {
        let mut layout = docked();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        assert!(!layout.move_item(NOTES, Target::Edge(Zone::Top), 0.5));
        layout.show(NOTES, Target::Stack(wave, Zone::Center), 0.5);
        assert!(!layout.is_visible(WAVE));
        layout.show(WAVE, Target::Edge(Zone::Left), 0.5);
        assert!(layout.is_visible(WAVE) && !layout.is_visible(NOTES));
        assert_eq!(layout.stack_of(NOTES).map(Stack::id), Some(wave));
    }

    #[test]
    fn removing_the_last_pane_leaves_the_chart_view_alone() {
        let mut layout = docked();
        assert!(layout.remove(WAVE));
        assert!(layout.remove(PROOF));
        assert!(!layout.remove(PROOF));
        assert!(!layout.remove(Item::Chart));
        assert_eq!(layout.encode(), "[0:chart]");
    }

    #[test]
    fn a_section_splits_in_half_once() {
        let mut layout = Layout::decode(PREVIOUS_SEKAI_DEFAULT).unwrap();
        let preview = layout
            .stack_of(Item::Pane(PaneKind::SekaiPreview))
            .map(Stack::id)
            .unwrap();
        let library = Item::Pane(PaneKind::SekaiLibrary);
        assert!(layout.move_item(library, Target::Stack(preview, Zone::Right), SIDE_SHARE));
        assert_eq!(
            layout.encode(),
            "row(0.3000:[0:chart],0.4800:row(0.5000:[0:preview],0.5000:[0:library]),0.2200:[0:inspector])"
        );
        let half = layout.stack_of(library).map(Stack::id).unwrap();
        let inspector = Item::Pane(PaneKind::SekaiInspector);
        for target in [
            Target::Stack(preview, Zone::Bottom),
            Target::Stack(half, Zone::Left),
        ] {
            assert!(!layout.can_move_item(inspector, target));
        }
        assert!(layout.move_item(inspector, Target::Stack(half, Zone::Center), SIDE_SHARE));
    }

    #[test]
    fn a_half_splits_once_its_section_is_whole_again() {
        let mut layout = docked();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        layout.show(
            NOTES,
            Target::Float(Rectangle {
                x: 0.0,
                y: 0.0,
                w: 300.0,
                h: 200.0,
            }),
            SIDE_SHARE,
        );
        assert!(!layout.move_item(NOTES, Target::Stack(wave, Zone::Left), SIDE_SHARE));
        assert!(layout.move_item(PROOF, Target::Stack(wave, Zone::Left), SIDE_SHARE));
        assert_eq!(
            layout.encode(),
            "row(0.7500:[0:chart],0.2500:row(0.5000:[0:proofread],0.5000:[0:wave]));float(0,0,300,200)[0:notes]"
        );
    }

    #[test]
    fn moving_a_tab_between_stacks_prunes_the_one_it_leaves() {
        let mut layout = docked();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        assert!(layout.move_item(PROOF, Target::Stack(wave, Zone::Center), 0.5));
        assert_eq!(
            layout.encode(),
            "row(0.7500:[0:chart],0.2500:[1:wave,proofread])"
        );
        assert!(layout.is_visible(PROOF) && !layout.is_visible(WAVE));
    }

    #[test]
    fn the_chart_view_never_floats_or_takes_tabs() {
        let mut layout = docked();
        let chart = layout.chart_stack();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        let before = layout.clone();
        let rectangle = Rectangle {
            x: 0.0,
            y: 0.0,
            w: 300.0,
            h: 200.0,
        };
        assert!(!layout.move_item(Item::Chart, Target::Edge(Zone::Left), 0.5));
        assert!(!layout.move_item(WAVE, Target::Stack(chart, Zone::Center), 0.5));
        assert!(!layout.move_stack(chart, Target::Float(rectangle), 0.5));
        assert!(!layout.move_stack(chart, Target::Stack(wave, Zone::Center), 0.5));
        assert!(!layout.move_stack(chart, Target::Stack(chart, Zone::Left), 0.5));
        assert_eq!(layout, before);
    }

    #[test]
    fn the_chart_view_docks_beside_a_stack_or_along_an_edge() {
        let mut layout = docked();
        let chart = layout.chart_stack();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        assert!(layout.move_stack(chart, Target::Stack(wave, Zone::Right), 0.75));
        assert_eq!(
            layout.encode(),
            "col(0.7500:row(0.2500:[0:wave],0.7500:[0:chart]),0.2500:[0:proofread])"
        );
        let chart = layout.chart_stack();
        assert!(layout.move_stack(chart, Target::Edge(Zone::Bottom), 0.75));
        assert_eq!(
            layout.encode(),
            "col(0.7500:[0:wave],0.2500:[0:proofread],3.0000:[0:chart])"
        );
    }

    #[test]
    fn the_chart_view_alone_stays_put() {
        let mut layout = Layout::decode("[0:chart]").unwrap();
        let chart = layout.chart_stack();
        assert!(!layout.move_stack(chart, Target::Edge(Zone::Left), 0.75));
        assert_eq!(layout.encode(), "[0:chart]");
    }

    #[test]
    fn a_lone_tab_dropped_on_its_own_stack_changes_nothing() {
        let mut layout = docked();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        let before = layout.clone();
        assert!(!layout.move_item(WAVE, Target::Stack(wave, Zone::Left), 0.5));
        assert!(!layout.move_item(WAVE, Target::Stack(wave, Zone::Center), 0.5));
        assert_eq!(layout, before);
    }

    #[test]
    fn floating_and_docking_back_round_trips() {
        let mut layout = docked();
        let rectangle = Rectangle {
            x: 40.0,
            y: 30.0,
            w: 300.0,
            h: 200.0,
        };
        assert!(layout.move_item(WAVE, Target::Float(rectangle), 0.5));
        assert_eq!(
            layout.encode(),
            "col(0.7500:[0:chart],0.2500:[0:proofread]);float(40,30,300,200)[0:wave]"
        );
        let floating = layout.floating()[0].stack().id();
        assert!(!layout.move_item(PROOF, Target::Stack(floating, Zone::Left), 0.5));
        assert!(layout.move_item(PROOF, Target::Stack(floating, Zone::Center), 0.5));
        let chart = layout.chart_stack();
        assert!(layout.move_stack(floating, Target::Stack(chart, Zone::Right), 0.25));
        assert_eq!(
            layout.encode(),
            "row(0.7500:[0:chart],0.2500:[1:wave,proofread])"
        );
    }

    #[test]
    fn resizing_keeps_the_pair_s_total() {
        let mut layout = docked();
        let Node::Split(root) = layout.root() else {
            panic!("a split")
        };
        let id = root.id();
        layout.resize(id, 0, 0.5);
        assert_eq!(
            layout.encode(),
            "col(0.5000:row(0.7500:[0:chart],0.2500:[0:wave]),0.5000:[0:proofread])"
        );
    }

    #[test]
    fn collapsing_hides_the_stack_but_keeps_it_in_the_layout() {
        let mut layout = docked();
        let wave = layout.stack_of(WAVE).map(Stack::id).unwrap();
        layout.toggle_collapsed(wave);
        assert!(layout.contains(WAVE) && !layout.is_visible(WAVE));
        assert!(layout.encode().contains("[0c:wave]"));
        layout.activate(wave, 0);
        assert!(layout.is_visible(WAVE));
        let chart = layout.chart_stack();
        layout.toggle_collapsed(chart);
        assert!(layout.is_visible(Item::Chart));
    }

    #[test]
    fn encoded_layouts_decode_to_the_same_layout() {
        let mut layout = docked();
        layout.show(
            NOTES,
            Target::Float(Rectangle {
                x: 1.0,
                y: 2.0,
                w: 3.0,
                h: 4.0,
            }),
            0.5,
        );
        layout.show(Item::Pane(PaneKind::Overview), Target::Edge(Zone::Top), 0.5);
        let floating = layout.stack_of(NOTES).map(Stack::id).unwrap();
        layout.toggle_collapsed(floating);
        let text = layout.encode();
        assert_eq!(
            Layout::decode(&text).map(|decoded| decoded.encode()),
            Some(text)
        );
    }

    #[test]
    fn malformed_or_invalid_layouts_are_rejected() {
        for text in [
            "",
            "[0:wave]",
            "[0:chart,wave]",
            "row(1:[0:chart],1:[0:chart])",
            "row(1:[0:chart],1:[0:wave],1:[0:wave])",
            "row(0:[0:chart],1:[0:wave])",
            "[1:chart]",
            "[0:chart];float(0,0,0,10)[0:wave]",
            "[0:chart];float(0,0,10,10)[0:chart]",
            "[0:chart]x",
            "[0:nope]",
        ] {
            assert_eq!(Layout::decode(text), None, "{text}");
        }
        assert_eq!(
            Layout::decode("row(1:[0:chart])").map(|layout| layout.encode()),
            Some("[0:chart]".into())
        );
    }

    #[test]
    fn targets_follow_the_pointer() {
        let dock = Rectangle {
            x: 0.0,
            y: 0.0,
            w: 1000.0,
            h: 800.0,
        };
        let chart = Hit {
            id: NodeId(0),
            rectangle: Rectangle {
                x: 0.0,
                y: 0.0,
                w: 700.0,
                h: 800.0,
            },
            chart: true,
            docked: true,
        };
        let wave = Hit {
            id: NodeId(1),
            rectangle: Rectangle {
                x: 708.0,
                y: 0.0,
                w: 292.0,
                h: 800.0,
            },
            chart: false,
            docked: true,
        };
        let float = Hit {
            id: NodeId(2),
            rectangle: Rectangle {
                x: 100.0,
                y: 100.0,
                w: 200.0,
                h: 200.0,
            },
            chart: false,
            docked: false,
        };
        let hits = [chart, wave, float];
        assert_eq!(
            target_at(dock, &hits, None, 5.0, 400.0),
            Target::Edge(Zone::Left)
        );
        assert_eq!(
            target_at(dock, &hits, None, 150.0, 120.0),
            Target::Stack(NodeId(2), Zone::Center)
        );
        assert!(matches!(
            target_at(dock, &hits, None, 350.0, 400.0),
            Target::Float(_)
        ));
        assert_eq!(
            target_at(dock, &hits, None, 998.0, 400.0),
            Target::Edge(Zone::Right)
        );
        assert_eq!(
            target_at(dock, &hits, None, 850.0, 4.0),
            Target::Stack(NodeId(1), Zone::Center)
        );
        assert_eq!(
            target_at(dock, &hits, None, 850.0, 798.0),
            Target::Edge(Zone::Bottom)
        );
        assert!(matches!(
            target_at(dock, &hits, None, 704.0, 400.0),
            Target::Float(_)
        ));
        assert!(matches!(
            target_at(dock, &hits, None, 120.0, 280.0),
            Target::Float(_)
        ));
        assert_eq!(
            target_at(dock, &hits, None, 750.0, 400.0),
            Target::Stack(NodeId(1), Zone::Left)
        );
        assert_eq!(
            target_at(dock, &hits, None, 350.0, 700.0),
            Target::Stack(NodeId(0), Zone::Bottom)
        );
        let wave_right = preview(
            dock,
            &hits,
            Target::Stack(NodeId(1), Zone::Right),
            SIDE_SHARE,
        )
        .unwrap();
        assert_eq!(
            wave_right,
            Rectangle {
                x: 854.0,
                y: 0.0,
                w: 146.0,
                h: 800.0
            }
        );
    }
}
