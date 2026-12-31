use std::collections::HashMap;

pub struct PageTokenPaginator<F, T> {
    fetch_page: F,
    token_param: String,
    _marker: std::marker::PhantomData<T>,
}

impl<F, T> PageTokenPaginator<F, T>
where
    F: FnMut(HashMap<String, String>) -> (Vec<T>, Option<String>),
{
    pub fn new(fetch_page: F) -> Self {
        Self {
            fetch_page,
            token_param: "page_token".into(),
            _marker: std::marker::PhantomData,
        }
    }

    pub fn items(&mut self, mut query: HashMap<String, String>) -> Vec<T> {
        let mut out = Vec::new();
        let mut token: Option<String> = None;
        loop {
            if let Some(ref t) = token {
                query.insert(self.token_param.clone(), t.clone());
            }
            let (items, next) = (self.fetch_page)(query.clone());
            out.extend(items);
            token = next;
            if token.is_none() {
                break;
            }
        }
        out
    }
}