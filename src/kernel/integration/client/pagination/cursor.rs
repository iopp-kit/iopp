use std::collections::HashMap;

pub struct CursorPaginator<F, T> {
    fetch_page: F,
    cursor_param: String,
    _marker: std::marker::PhantomData<T>,
}

impl<F, T> CursorPaginator<F, T>
where
    F: FnMut(HashMap<String, String>) -> (Vec<T>, Option<String>),
{
    pub fn new(fetch_page: F) -> Self {
        Self {
            fetch_page,
            cursor_param: "cursor".into(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn with_cursor_param(mut self, param: impl Into<String>) -> Self {
        self.cursor_param = param.into();
        self
    }

    pub fn items(&mut self, mut query: HashMap<String, String>) -> Vec<T> {
        let mut out = Vec::new();
        let mut next_cursor: Option<String> = None;
        loop {
            if let Some(ref cursor) = next_cursor {
                query.insert(self.cursor_param.clone(), cursor.clone());
            }
            let (items, cursor) = (self.fetch_page)(query.clone());
            out.extend(items);
            next_cursor = cursor;
            if next_cursor.is_none() {
                break;
            }
        }
        out
    }
}