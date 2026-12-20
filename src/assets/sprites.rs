use bevy::prelude::*;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
#[repr(usize)]
pub enum Sheet {
    Esineet,
    PlayerShip,
    Count,
}

impl Sheet {
    pub const COUNT: usize = Self::Count as usize;
}

#[derive(Clone)]
pub struct AtlasEntry {
    pub image: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
}

#[derive(Resource)]
pub struct SpriteBank {
    sheets: [Option<AtlasEntry>; Sheet::COUNT],
}

impl Default for SpriteBank {
    fn default() -> Self {
        Self {
            sheets: std::array::from_fn(|_| None),
        }
    }
}

impl SpriteBank {
    pub fn insert(
        &mut self,
        sheet: Sheet,
        image: Handle<Image>,
        layout: Handle<TextureAtlasLayout>,
    ) {
        self.sheets[sheet as usize] = Some(AtlasEntry { image, layout });
    }

    pub fn entry(&self, sheet: Sheet) -> &AtlasEntry {
        self.sheets[sheet as usize]
            .as_ref()
            .expect("sheet not registered in SpriteBank")
    }

    pub fn sprite(&self, sheet: Sheet, index: usize) -> Sprite {
        let entry = self.entry(sheet);
        Sprite {
            image: entry.image.clone(),
            texture_atlas: Some(TextureAtlas {
                layout: entry.layout.clone(),
                index,
            }),
            ..default()
        }
    }
}

pub trait SheetSprites: Copy + 'static {
    const SHEET: Sheet;
    const ALL: &'static [Self];

    fn rect(self) -> URect;
    fn index(self) -> usize;

    fn sprite(self, bank: &SpriteBank) -> Sprite {
        bank.sprite(Self::SHEET, self.index())
    }
}

#[macro_export]
macro_rules! define_sheet_sprites {
    (
        $enum_name:ident => $sheet:expr,
        $(
            $variant:ident => ($min_x:expr, $min_y:expr, $max_x:expr, $max_y:expr)
        ),* $(,)?
    ) => {
        #[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
        #[repr(usize)]
        pub enum $enum_name {
            $($variant),*
        }

        impl $crate::assets::sprites::SheetSprites for $enum_name {
            const SHEET: $crate::assets::sprites::Sheet = $sheet;
            const ALL: &'static [Self] = &[
                $(Self::$variant),*
            ];

            fn rect(self) -> bevy::prelude::URect {
                match self {
                    $(
                        Self::$variant => bevy::prelude::URect::new($min_x, $min_y, $max_x, $max_y),
                    )*
                }
            }

            fn index(self) -> usize {
                self as usize
            }
        }
    };
}

pub fn register_sheet<T: SheetSprites>(
    bank: &mut SpriteBank,
    asset_server: &AssetServer,
    layouts: &mut Assets<TextureAtlasLayout>,
    path: impl Into<String>,
    sheet_size: UVec2,
) {
    let image: Handle<Image> = asset_server.load(path.into());
    let mut layout = TextureAtlasLayout::new_empty(sheet_size);

    for (expected_index, &sprite_id) in T::ALL.iter().enumerate() {
        let index = layout.add_texture(sprite_id.rect());
        debug_assert_eq!(index, expected_index);
        debug_assert_eq!(index, sprite_id.index());
    }

    bank.insert(T::SHEET, image, layouts.add(layout));
}

define_sheet_sprites! {
    EsineetSprite => Sheet::Esineet,
    Player => (25, 40, 33, 48),
    AlienEarth => (116, 65, 148, 97),
}
