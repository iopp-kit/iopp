use std::collections::HashMap;

pub fn parse_next_link(link_header: Option<&str>) -> Option<String> {
    let link_header = link_header?;
    for part in link_header.split(',') {
        let part = part.trim();
        if !part.contains("rel=\"next\"") {
            continue;
        }
        if !part.starts_with('<') {
            continue;
        }
        let end = part.find('>')?;
        return Some(part[1..end].to_string());
    }
    None
}

pub struct LinkHeaderPaginator<F, T> {
    fetch_page: F,
    _marker: std::marker::PhantomData<T>,
}

impl<F, T> LinkHeaderPaginator<F, T>
where
    F: FnMut(Option<String>, HashMap<String, String>) -> (Vec<T>, Option<String>),
{
    pub fn new(fetch_page: F) -> Self {
        Self {
            fetch_page,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn items(&mut self, query: HashMap<String, String>) -> Vec<T> {
        let mut out = Vec::new();
        let mut next_url: Option<String> = None;
        loop {
            let (items, link_header) = (self.fetch_page)(next_url.clone(), query.clone());
            out.extend(items);
            next_url = parse_next_link(link_header.as_deref());
            if next_url.is_none() {
                break;
            }
        }
        out
    }
}