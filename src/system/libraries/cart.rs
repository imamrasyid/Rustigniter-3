use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct CiCartItem {
    pub row_id: String,
    pub id: String,
    pub name: String,
    pub price: f64,
    pub quantity: u64,
    pub options: HashMap<String, String>,
}

#[derive(Clone, Debug, Default)]
pub struct CiCart {
    items: Vec<CiCartItem>,
}

impl CiCart {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn contents(&self) -> &[CiCartItem] {
        &self.items
    }
    pub fn total_items(&self) -> u64 {
        self.items.iter().map(|item| item.quantity).sum()
    }
    pub fn total(&self) -> f64 {
        self.items
            .iter()
            .map(|item| item.price * item.quantity as f64)
            .sum()
    }
    pub fn insert(&mut self, mut item: CiCartItem) -> bool {
        if item.id.is_empty() || item.name.is_empty() || item.price < 0.0 || item.quantity == 0 {
            return false;
        }
        item.row_id = row_id(&item);
        if let Some(existing) = self
            .items
            .iter_mut()
            .find(|existing| existing.row_id == item.row_id)
        {
            existing.quantity += item.quantity;
        } else {
            self.items.push(item);
        }
        true
    }
    pub fn update(&mut self, row_id: &str, quantity: u64) -> bool {
        let Some(index) = self.items.iter().position(|item| item.row_id == row_id) else {
            return false;
        };
        if quantity == 0 {
            self.items.remove(index);
        } else {
            self.items[index].quantity = quantity;
        }
        true
    }
    pub fn remove(&mut self, row_id: &str) -> bool {
        let len = self.items.len();
        self.items.retain(|item| item.row_id != row_id);
        len != self.items.len()
    }
    pub fn destroy(&mut self) {
        self.items.clear();
    }
}

fn row_id(item: &CiCartItem) -> String {
    let mut row = format!("{}:{}", item.id, item.name);
    let mut options: Vec<_> = item.options.iter().collect();
    options.sort_by(|left, right| left.0.cmp(right.0));
    for (key, value) in options {
        row.push_str(&format!("|{key}={value}"));
    }
    row
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn manages_cart_totals_and_rows() {
        let mut cart = CiCart::new();
        let item = CiCartItem {
            row_id: String::new(),
            id: "sku-1".into(),
            name: "Book".into(),
            price: 10.0,
            quantity: 2,
            options: HashMap::new(),
        };
        assert!(cart.insert(item.clone()));
        assert!(cart.insert(item));
        assert_eq!(cart.total_items(), 4);
        assert_eq!(cart.total(), 40.0);
        let row = cart.contents()[0].row_id.clone();
        assert!(cart.update(&row, 1));
        assert_eq!(cart.total(), 10.0);
        assert!(cart.remove(&row));
        assert_eq!(cart.total_items(), 0);
    }

    #[test]
    fn option_order_does_not_change_row_identity() {
        let mut first = HashMap::new();
        first.insert("size".into(), "L".into());
        first.insert("color".into(), "blue".into());
        let mut second = HashMap::new();
        second.insert("color".into(), "blue".into());
        second.insert("size".into(), "L".into());
        let base = |options| CiCartItem {
            row_id: String::new(),
            id: "sku".into(),
            name: "shirt".into(),
            price: 1.0,
            quantity: 1,
            options,
        };
        let mut left = CiCart::new();
        let mut right = CiCart::new();
        left.insert(base(first));
        right.insert(base(second));
        assert_eq!(left.contents()[0].row_id, right.contents()[0].row_id);
    }
}
