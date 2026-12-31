use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use kernel::{
    CursorPaginator, LinkHeaderPaginator, OffsetPaginator, PageTokenPaginator,
};
use serde_json::Value;

fn fixtures_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pagination")
}

fn read_fixture(name: &str) -> Vec<Value> {
    let text = fs::read_to_string(fixtures_dir().join(name)).expect("fixture");
    serde_json::from_str(&text).expect("json")
}

#[test]
fn pagination_fixtures_each_strategy_lists_unique_items() {
    let cursor_pages = read_fixture("cursor.json");
    let offset_pages = read_fixture("offset.json");
    let token_pages = read_fixture("page_token.json");
    let link_pages = read_fixture("link_header.json");

    let mut cursor_index = 0usize;
    let mut cursor = CursorPaginator::new(move |_query: HashMap<String, String>| {
        let page = &cursor_pages[cursor_index];
        cursor_index += 1;
        let items: Vec<i64> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect();
        let next = page["next"].as_str().map(str::to_string);
        (items, next)
    });
    let cursor_items = cursor.items(HashMap::new());

    let mut offset_index = 0usize;
    let mut offset = OffsetPaginator::new(
        move |_query: HashMap<String, String>| {
            let page = &offset_pages[offset_index];
            offset_index += 1;
            page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect()
        },
        2,
    );
    let offset_items = offset.items(HashMap::new());

    let mut token_index = 0usize;
    let mut token = PageTokenPaginator::new(move |_query: HashMap<String, String>| {
        let page = &token_pages[token_index];
        token_index += 1;
        let items: Vec<i64> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap())
            .collect();
        let next = page["next"].as_str().map(str::to_string);
        (items, next)
    });
    let token_items = token.items(HashMap::new());

    let mut link_index = 0usize;
    let mut link = LinkHeaderPaginator::new(
        move |_next_url: Option<String>, _query: HashMap<String, String>| {
            let page = &link_pages[link_index];
            link_index += 1;
            let items: Vec<i64> = page["items"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect();
            let header = page["link"].as_str().map(str::to_string);
            (items, header)
        },
    );
    let link_items = link.items(HashMap::new());

    assert_eq!(cursor_items, vec![1, 2, 3]);
    assert_eq!(offset_items, vec![1, 2, 3]);
    assert_eq!(token_items, vec![1, 2, 3]);
    assert_eq!(link_items, vec![1, 2, 3]);
}