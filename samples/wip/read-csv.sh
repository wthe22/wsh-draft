
struct Order {
    field id: str
    field create_time: datetime
    field items: list[OrderItem]
}

struct OrderItem {
    field id: str
    field qty: int
}

struct Item {
    field id: str
    field sku: str
    field name: str
    field variant: str
    field price: float
}

struct ItemUsage {
    field item_id: str
    field qty: int
    field price: float
    field total: float

    fn total() -> float {
        $self.qty * $self.price
    }
}

fn main() {
    # Create dummy items
    set items = [
    ]

    # Create dummy orders

    # Calculate
}
