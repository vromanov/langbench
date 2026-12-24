//! The folders and files that a scan found, in one list. A node always stands after its parent.

pub const FILE: u8 = 0;
pub const FOLDER: u8 = 1;
/// A link or a junction, which is shown and never followed.
pub const LINK: u8 = 2;

const BACKSLASH: u16 = 92;

/// What a folder's listing gives. The name is a range of the listing's names.
#[derive(Clone, Copy)]
pub struct Entry {
    pub name_at: u32,
    pub name_length: u16,
    pub kind: u8,
    pub size: u64,
}

#[derive(Clone, Copy)]
pub struct Node {
    /// After `roll_up`, a folder's size is that of all it holds.
    pub size: u64,
    pub files: u32,
    pub parent: u32,
    pub first_child: u32,
    pub children: u32,
    pub name_at: u32,
    pub name_length: u16,
    pub kind: u8,
}

pub struct Tree {
    pub nodes: Vec<Node>,
    names: Vec<u16>,
    pub files: u64,
    pub folders: u64,
    pub bytes: u64,
    pub unreadable: u64,
}

impl Tree {
    pub fn new(root: &[u16]) -> Tree {
        let mut names = Vec::new();
        names.extend_from_slice(root);
        let node = Node {
            size: 0,
            files: 0,
            parent: 0,
            first_child: 0,
            children: 0,
            name_at: 0,
            name_length: root.len() as u16,
            kind: FOLDER,
        };
        let mut nodes = Vec::new();
        nodes.push(node);
        Tree { nodes, names, files: 0, folders: 1, bytes: 0, unreadable: 0 }
    }

    /// Adds what a folder holds, and puts the folders among it in `queue`.
    pub fn add_children(&mut self, folder: u32, entries: &[Entry], names: &[u16], queue: &mut Vec<u32>) {
        let first = self.nodes.len() as u32;
        let base = self.names.len() as u32;
        self.nodes[folder as usize].first_child = first;
        self.nodes[folder as usize].children = entries.len() as u32;
        self.names.extend_from_slice(names);
        for entry in entries {
            if entry.kind == FOLDER {
                queue.push(self.nodes.len() as u32);
                self.folders += 1;
            } else {
                self.files += 1;
                self.bytes += entry.size;
            }
            self.nodes.push(Node {
                size: entry.size,
                files: if entry.kind == FOLDER { 0 } else { 1 },
                parent: folder,
                first_child: 0,
                children: 0,
                name_at: base + entry.name_at,
                name_length: entry.name_length,
                kind: entry.kind,
            });
        }
    }

    pub fn name(&self, node: u32) -> &[u16] {
        let node = self.nodes[node as usize];
        let start = node.name_at as usize;
        &self.names[start..start + node.name_length as usize]
    }

    pub fn path(&self, node: u32) -> Vec<u16> {
        let mut steps = Vec::new();
        let mut at = node;
        while at != 0 {
            steps.push(at);
            at = self.nodes[at as usize].parent;
        }
        let mut path = Vec::new();
        path.extend_from_slice(self.name(0));
        while let Some(step) = steps.pop() {
            if path[path.len() - 1] != BACKSLASH {
                path.push(BACKSLASH);
            }
            path.extend_from_slice(self.name(step));
        }
        path
    }

    /// Adds each node's size to its parent's. Going backwards, a folder is complete before it is added.
    pub fn roll_up(&mut self) {
        let mut i = self.nodes.len();
        while i > 1 {
            i -= 1;
            let node = self.nodes[i];
            let parent = &mut self.nodes[node.parent as usize];
            parent.size += node.size;
            parent.files += node.files;
        }
    }

    /// A folder's children, from the largest to the smallest.
    pub fn largest_first(&self, folder: u32) -> Vec<u32> {
        let node = self.nodes[folder as usize];
        let mut children: Vec<u32> = (node.first_child..node.first_child + node.children).collect();
        children.sort_by(|a, b| self.nodes[*b as usize].size.cmp(&self.nodes[*a as usize].size));
        children
    }
}
