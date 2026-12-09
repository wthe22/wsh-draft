# Orders and items: how many of each item were sold, and for how much.
# The owner's wip/read-csv.sh, finished for draft 2.

struct Item {
    field id: str
    field sku: str
    field name: str
    field variant: str = ""
    field price: float
}

struct OrderItem {
    field id: str            # an Item's id
    field qty: int = 1
}

enum Status { pending, paid, shipped, cancelled }

struct Order {
    field id: str
    field create_time: datetime = $(datetime)      # worked out each time an order is made
    field items: list[OrderItem]
    field status: Status = pending
}

struct ItemUsage {
    field item: Item
    field qty: int = 0

    # Computed, so a method only: wip had a field and a method both named total.
    fn total(self) -> float {
        $[$self.qty * $self.item.price]
    }
}

fn main() {
    # Dummy items. Where the type is known, a map is made into the struct: each value is read by its
    # field's type, and a missing or unknown field is an error before running.
    # A price is 1.5, not 1.50: a number is written as it reads back. The output shows two places.
    set items: list[Item] = [
        {id: I1, sku: "PEN-BLK", name: Pen, variant: Black, price: 1.5},
        {id: I2, sku: "PEN-RED", name: Pen, variant: Red, price: 1.5},
        {id: I3, sku: "NB-A5", name: Notebook, price: 3.2},
    ]

    # Dummy orders. status: shipped is read as a Status, because the field's type is known.
    set orders: list[Order] = [
        {id: O1, create_time: 2026-12-01_09:30:00, items: [{id: I1, qty: 2}, {id: I3}], status: shipped},
        {id: O2, create_time: 2026-12-02_14:05:00, items: [{id: I2, qty: 5}]},
        {id: O3, items: [{id: I1}, {id: I2}, {id: I3, qty: 2}]},
    ]

    # Calculate: one ItemUsage per item, by item id
    set usage: map[str, ItemUsage] = {}
    for item in $items {
        set usage[$item.id] = {item: $item}
    }
    for order in $orders {
        for line in $order.items {
            set usage[$line.id].qty += $line.qty     # an id with no item stops the script here
        }
    }

    for [_, u] in $usage {
        echo $"{u.item.sku}: {u.qty} x {u.item.price:.2f} = {u.total():.2f}"
    }
    set totals = $[for [_, u] in $usage { $u.total() }]
    echo $"Total: {totals.sum():.2f}"

    # The block's lines are read as anywhere else, so its if needs its own $[ ].
    set unpaid = $[for order in $orders {
        if $[$order.status != pending] { skip }
        $order.id
    }]
    echo Unpaid orders: $unpaid.join(", ")

    # Every Status has an arm: leaving one out is an error before running.
    for order in $orders {
        set note = $[match $order.status {
            pending => "waiting for payment",
            paid => "to ship",
            shipped => "done",
            cancelled => "cancelled",
        }]
        echo $"{order.id}: {note}"
    }
}

# PEN-BLK: 3 x 1.50 = 4.50
# PEN-RED: 6 x 1.50 = 9.00
# NB-A5: 3 x 3.20 = 9.60
# Total: 23.10
# Unpaid orders: O2, O3
# O1: done
# O2: waiting for payment
# O3: waiting for payment

# From files instead: each row is checked against the type as it is read, and one that does not fit stops
# the script, naming the file, the row and the field.
#
#   set items: list[Item] = $(csv items.csv)
#   set orders: list[Order] = $(json orders.json)
