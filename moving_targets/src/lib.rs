#[derive(Debug, PartialEq, Eq)]
pub struct Target {
    pub size: u32,
    pub xp: u32,
}

pub struct Field {
    head: Link,
}

type Link = Option<Box<Node>>;

struct Node {
    elem: Target,
    next: Link,
}

impl Field {
    pub fn new() -> Self {
        Self{head:None}
    }

    pub fn push(&mut self, target: Target) {
        let next = self.head.take();
         let node = Node{
            elem:target,
            next,
         };
         self.head = Some(Box::new(node))
    }

    pub fn pop(&mut self) -> Option<Target> {
        let head =  self.head.take();
          
       match head {
        None=> None ,
        Some(node) =>  {
            self.head = node.next;
             Some(node.elem)
        }
       }
    }

    pub fn peek(&self) -> Option<&Target> {
        self.head.as_ref().map(|node| &node.elem)
    }

    pub fn peek_mut(&mut self) -> Option<&mut Target> {
        self.head.as_mut().map(|node| &mut node.elem)
    }
}
