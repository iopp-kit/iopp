use std::collections::HashMap;

pub struct OffsetPaginator<F, T> {
    fetch_page: F,
    offset_param: String,
    limit_param: String,
    page_size: u32,
    _marker: std::marker::PhantomData<T>,
}

impl<F, T> OffsetPaginator<F, T>
where
    F: FnMut(HashMap<String, String>) -> Vec<T>,
{
    pub fn new(fetch_page: F, page_size: u32) -> Self {
        Self {
            fetch_page,
            offset_param: "offset".into(),
            limit_param: "limit".into(),
            page_size,
            _marker: std::marker::PhantomData,
        }
    }

    pub fn items(&mut self, query: HashMap<String, String>) -> Vec<T> {
        let mut out = Vec::new();
        let mut offset = 0u32;
        loop {
            let mut page_query = query.clone();
            page_query.insert(self.offset_param.clone(), offset.to_string());
            page_query.insert(self.limit_param.clone(), self.page_size.to_string());
            let items = (self.fetch_page)(page_query);
            let count = items.len() as u32;
            out.extend(items);
            if count < self.page_size {
                break;
            }
            offset += self.page_size;
        }
        out
    }
}