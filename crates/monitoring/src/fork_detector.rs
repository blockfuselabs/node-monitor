use node_monitor_node::Node;

pub async fn find_split_point(
    _node_a: &dyn Node,
    _node_b: &dyn Node,
    _highest_common: u64,
) -> Option<u64> {
    todo!()
}

pub async fn same_chain_at(
    _node_a: &dyn Node,
    _node_b: &dyn Node,
    _block_num: u64,
) -> bool {
    todo!()
}
