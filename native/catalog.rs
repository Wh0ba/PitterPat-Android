use pitterpat_core::{
    animals::Species,
    cursor::{Colour, Shape},
    raster::Outline,
    wear::Accessory,
};

pub fn catalog() -> String {
    let animals = Species::ALL
        .into_iter()
        .enumerate()
        .filter(|(_, s)| s.id() != "pig")
        .map(|(index, s)| {
            let h = s.habits();
            let coats = s
                .blueprint()
                .coats
                .iter()
                .map(|c| c.name)
                .collect::<Vec<_>>();
            let moves = h.moves.iter().map(|m| m.label).collect::<Vec<_>>();
            format!(
                r#"{{"index":{},"id":{:?},"name":{:?},"coats":{:?},"moves":{:?}}}"#,
                index,
                s.id(),
                h.name,
                coats,
                moves
            )
        })
        .collect::<Vec<_>>();
    format!(
        r#"{{"species":[{}],"accessories":{:?},"outlines":{:?},"shapes":{:?},"colours":{:?}}}"#,
        animals.join(","),
        Accessory::ALL.map(Accessory::id),
        Outline::ALL.map(Outline::id),
        Shape::ALL.map(Shape::id),
        Colour::ALL.map(Colour::id)
    )
}
