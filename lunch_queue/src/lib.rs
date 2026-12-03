    #[derive(Debug, Clone)]
    pub struct Queue {
        pub node: Link,
    }

    pub type Link = Option<Box<Person>>;

    #[derive(Debug, Clone)]
    pub struct Person {
        pub name: String,
        pub discount: i32,
        pub next_person: Link,
    }

    impl Queue {
        pub fn new() -> Queue {
            Self {
                node : None,
            }
        }

        pub fn add(&mut self, name: String, discount: i32) {
            let next_person =  self.node.take();
            let person =  Person{name,discount,next_person};
            self.node = Some(Box::new(person));
        }

        pub fn invert_queue(&mut self) {
            let mut current =  self.node.take();
            let mut prev =  None;
            while let Some(mut node) = current {
                let next = node.next_person.take();
                node.next_person = prev;
                prev = Some(node);
                current = next;

            }
            self.node =prev;
        }

        pub fn rm(&mut self) -> Option<(String, i32)> {
            self.invert_queue();
            let first =  self.node.take()?;
            self.invert_queue();
            Some((first.name,first.discount))

        }

        pub fn search(&self, name: &str) -> Option<(&String, &i32)> {
            let mut current =  self.node.as_deref();
            while let Some(persone) = current {
                if persone.name == name {
                    return Some((&persone.name,&persone.discount));
                }
                current = persone.next_person.as_deref();
            }
            None
        }
    }
