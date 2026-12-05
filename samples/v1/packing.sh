
set schema = {}
set schema."{date}/items/*" = {
    type: map
    content:
        pic/*: int
        name: string
        variant/{name}/quantity: int
        variant/{name}/price: int
        variant/{name}/subtotal: int
        paid: int | none
        resi: string | none
        note: string | none
        link: string

    >>> schema/"{date}/pic"
    type: map
    content
        {id}: string
}

set data = {}
set data."24 Sep" = {
    items: [],
    pic: {},
}
set data."24 Sep".items += {
    pic: 1.jpg,
    name: Pipa Water Trap,
    variant: {
        AS6D: {
            quantity: 30,
            price: 126,
            subtotal: 3780
        }
    },
    paid: 3775,
    resi: SF0001,
    note: ,
    link: tb.com/item?id=xxx
}
