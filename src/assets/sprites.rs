use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
#[repr(usize)]
pub enum SpriteId {
    Player = 0,
}

impl SpriteId {
    pub const ALL: &'static [SpriteId] = &[
        SpriteId::Player,
    ];

    fn rect(self) -> URect {
        match self {
            SpriteId::Player => URect::new(25, 40, 33, 48),
        }
    }
}

#[derive(Resource)]
pub struct SpriteAtlas {
    image: Handle<Image>,
    layout: Handle<TextureAtlasLayout>,
}

impl SpriteAtlas {
    pub fn new(
        image: Handle<Image>,
        sheet_size: UVec2,
        layouts: &mut Assets<TextureAtlasLayout>,
    ) -> Self {
        let mut layout = TextureAtlasLayout::new_empty(sheet_size);

        for (expected_index, &sprite_id) in SpriteId::ALL.iter().enumerate() {
            let index = layout.add_texture(sprite_id.rect());
            debug_assert_eq!(index, expected_index);
            debug_assert_eq!(index, sprite_id as usize);
        }

        let layout_handle = layouts.add(layout);

        Self {
            image,
            layout: layout_handle,
        }
    }

    pub fn get(&self, id: SpriteId) -> Sprite {
        Sprite {
            image: self.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: self.layout.clone(),
                index: id as usize,
            }),
            ..default()
        }
    }
}