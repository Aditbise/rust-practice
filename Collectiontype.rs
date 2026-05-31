std::collection::*;

fn main(){
   //Hash Map
   // declare : use std::collection::HashMap;
   let mut hashmap: HashMap<String,i32>=HashMap::new();
   hashmap.insert("a".to_string(),1);
   
   //BTreeMap
   // declare : use std::collection::BTreeMap;
   let mut btreemap=BTreeMap::new();
   btreemap.insert(1,"one");
   
   //HashSet
   // declare : use std::collection::HashSet;
   let mut hashset: HashSet<i32>=HAshSet::new();
   hashset.insert(10);
   
   //BTreeSet
   // declare : use std::collection::BTreeSet;
   let mut btreeset=BTreeSet::new();
   btreeset.insert(2);
   
   //VecDeque
   // declare : use std::collection::VecDeque;
   let mut dq:VecDeque<i32>=VecDeque::new();
   dq.push_front(1);
   dq.push_back(2);
   
   //LinkedList
   // declare : use std::collection::LinkedList;
   let mut llist:LinkedList<i32>=LinkedList::new();
   llist.push_back(1);

   //BinaryHeap
   let mut heap:BinaryHeap<i32>=BinaryHeap::new();
   heap.push(12);

   


}
