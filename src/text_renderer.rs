use bevy::prelude::*;
use std::collections::HashMap;

const CELL_H: u32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextVerticalAlign {
    #[default]
    Up,
    Centre,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextHorizontalAlign {
    #[default]
    Left,
    Centre,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextBufferSettings {
    pub scale_doubles: u8,
    pub monospace: bool,
    pub vertical_align: TextVerticalAlign,
    pub horizontal_align: TextHorizontalAlign,
    pub max_line_width: Option<u32>,
}

impl TextBufferSettings {
    pub fn centered(scale_doubles: u8) -> Self {
        Self {
            scale_doubles,
            vertical_align: TextVerticalAlign::Centre,
            horizontal_align: TextHorizontalAlign::Centre,
            ..default()
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextEffects {
    pub color: Option<[u8; 4]>,
}

#[derive(Clone, Debug)]
pub struct TextGlyph {
    pub atlas_index: usize,
    pub width: u32,
    pub location: UVec2,
    pub effects: TextEffects,
    pub index: usize,
}

#[derive(Component, Clone, Debug, Default)]
pub struct TextBuffer {
    pub raw: String,
    pub glyphs: Vec<TextGlyph>,
    pub settings: TextBufferSettings,
    pub bounds: UVec2,
    pub dirty: bool,
}

impl TextBuffer {
    pub fn new(raw: impl Into<String>) -> Self {
        Self {
            raw: raw.into(),
            glyphs: Vec::new(),
            settings: TextBufferSettings::default(),
            bounds: UVec2::ZERO,
            dirty: true,
        }
    }

    pub fn set_raw(&mut self, raw: impl Into<String>) {
        self.raw = raw.into();
        self.dirty = true;
    }

    pub fn set_vertical_align(&mut self, align: TextVerticalAlign) {
        if self.settings.vertical_align != align {
            self.settings.vertical_align = align;
            self.dirty = true;
        }
    }

    pub fn set_horizontal_align(&mut self, align: TextHorizontalAlign) {
        if self.settings.horizontal_align != align {
            self.settings.horizontal_align = align;
            self.dirty = true;
        }
    }

    pub fn set_max_line_width(&mut self, width: Option<u32>) {
        if self.settings.max_line_width != width {
            self.settings.max_line_width = width;
            self.dirty = true;
        }
    }

    pub fn rebuild(&mut self, atlas: &GlyphAtlas) {
        self.glyphs.clear();

        let scale = 1u32 << self.settings.scale_doubles;
        let line_stride = (CELL_H + 1) * scale;

        let mut effects = TextEffects::default();
        let mut chars = self.raw.char_indices().peekable();
        let mut cursor_x = 0u32;
        let mut line_index = 0u32;
        let mut max_width = 0u32;

        let white_space_width = 2 * scale;
        let letter_gap = scale;

        while let Some((index, ch)) = chars.next() {
            if ch == '{' {
                let mut tag = String::new();
                let mut closed = false;
                while let Some((_, inner)) = chars.next() {
                    if inner == '}' {
                        closed = true;
                        break;
                    }
                    tag.push(inner);
                }
                if closed {
                    parse_effect_tag(&tag, &mut effects);
                    continue;
                }
            }

            if ch == ' ' {
                if self
                    .settings
                    .max_line_width
                    .is_some_and(|max| cursor_x + white_space_width > max)
                {
                    max_width = max_width.max(cursor_x);
                    cursor_x = 0;
                    line_index += 1;
                    continue;
                }
                cursor_x += white_space_width;
                continue;
            }

            if ch == '\n' {
                max_width = max_width.max(cursor_x);
                cursor_x = 0;
                line_index += 1;
                continue;
            }

            if let Some(&(atlas_index, width)) = atlas.map.get(&ch) {
                let glyph_w = if self.settings.monospace {
                    5 * scale
                } else {
                    width * scale
                };
                if cursor_x > 0
                    && self
                        .settings
                        .max_line_width
                        .is_some_and(|max| cursor_x + glyph_w > max)
                {
                    max_width = max_width.max(cursor_x);
                    cursor_x = 0;
                    line_index += 1;
                }
                self.glyphs.push(TextGlyph {
                    atlas_index,
                    width: if self.settings.monospace { 5 } else { width },
                    location: UVec2::new(cursor_x, line_index * line_stride),
                    effects: effects.clone(),
                    index,
                });
                cursor_x += glyph_w + letter_gap;
            }
        }

        max_width = max_width.max(cursor_x);
        let lines = line_index + 1;
        if self.settings.horizontal_align == TextHorizontalAlign::Centre {
            let mut line_widths = vec![0; lines as usize];
            for glyph in &self.glyphs {
                let line = (glyph.location.y / line_stride) as usize;
                line_widths[line] = line_widths[line].max(glyph.location.x + glyph.width * scale);
            }
            for glyph in &mut self.glyphs {
                let line = (glyph.location.y / line_stride) as usize;
                glyph.location.x += (max_width - line_widths[line]) / 2;
            }
        }
        self.bounds = UVec2::new(max_width, lines * line_stride);
        self.dirty = false;
    }
}

#[derive(Resource)]
pub struct GlyphAtlas {
    pub texture: Handle<Image>,
    pub layout: Handle<TextureAtlasLayout>,
    pub map: HashMap<char, (usize, u32)>,
}

impl GlyphAtlas {
    pub fn setup(texture: Handle<Image>, layouts: &mut Assets<TextureAtlasLayout>) -> Self {
        let rows: &[&[(char, u32)]] = &[
            &[
                ('A', 4),
                ('B', 3),
                ('C', 3),
                ('D', 3),
                ('E', 3),
                ('F', 3),
                ('G', 4),
                ('H', 4),
                ('I', 1),
                ('J', 3),
                ('K', 3),
                ('L', 3),
                ('M', 5),
                ('N', 4),
                ('O', 4),
            ],
            &[
                ('P', 3),
                ('Q', 3),
                ('R', 3),
                ('S', 3),
                ('T', 3),
                ('U', 4),
                ('V', 5),
                ('W', 5),
                ('X', 5),
                ('Y', 5),
                ('Z', 3),
                ('Ä', 4),
                ('Ö', 4),
            ],
            &[
                ('1', 2),
                ('2', 3),
                ('3', 3),
                ('4', 3),
                ('5', 3),
                ('6', 3),
                ('7', 3),
                ('8', 3),
                ('9', 3),
                ('0', 4),
                ('+', 3),
                ('-', 3),
                ('_', 4),
                ('!', 1),
                ('?', 4),
                ('[', 2),
            ],
            &[
                (']', 2),
                ('(', 2),
                (')', 2),
                ('/', 3),
                (':', 1),
                ('\'', 2),
                ('<', 3),
                ('>', 3),
                ('¤', 5),
                ('*', 5),
                ('=', 3),
            ],
        ];

        let total_glyphs: usize = rows.iter().map(|r| r.len()).sum();
        let row_stride = CELL_H + 1;

        let sheet_width = rows
            .iter()
            .map(|row| {
                row.iter()
                    .map(|&(_, w)| w + 1)
                    .sum::<u32>()
                    .saturating_sub(1)
            })
            .max()
            .unwrap_or(1)
            .max(1);
        let max_y = (rows.len() as u32 * row_stride).max(CELL_H);

        let mut cursor_x = 0;
        let mut cursor_y = 0;

        let mut layout = TextureAtlasLayout::new_empty(UVec2::new(sheet_width, max_y));
        let mut map = HashMap::with_capacity(total_glyphs);

        for &row in rows.iter() {
            for &(ch, width) in row {
                let rect = URect::new(cursor_x, cursor_y, cursor_x + width, cursor_y + CELL_H);
                let atlas_index = layout.add_texture(rect);
                map.insert(ch, (atlas_index, width));
                cursor_x += width + 1;
            }
            cursor_y += row_stride;
            cursor_x = 0;
        }

        let layout_handle = layouts.add(layout);

        Self {
            texture,
            layout: layout_handle,
            map,
        }
    }
}

pub struct TextRenderPluging;

impl Plugin for TextRenderPluging {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_text_buffers);
    }
}

fn parse_effect_tag(tag: &str, effects: &mut TextEffects) {
    let tag = tag.trim().to_ascii_lowercase();

    if tag == "/" {
        *effects = TextEffects::default();
        return;
    }

    let trimmed = tag.trim();
    if let Some(hex) = trimmed.strip_prefix("c=") {
        if let Some(color) = parse_hex_color(hex.trim()) {
            effects.color = Some(color);
        }
    } else if trimmed == "/c" {
        effects.color = None;
    }
}

fn parse_hex_color(hex: &str) -> Option<[u8; 4]> {
    let hex = hex.strip_prefix('#').unwrap_or(hex);
    match hex.len() {
        6 => {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some([r, g, b, 255])
        }
        _ => None,
    }
}

#[derive(Component)]
struct TextGlyphChild;

fn sync_text_buffers(
    mut commands: Commands,
    atlas: Option<Res<GlyphAtlas>>,
    mut buffers: Query<(Entity, &mut TextBuffer, Option<&Children>)>,
    glyph_children: Query<(), With<TextGlyphChild>>,
) {
    let Some(atlas) = atlas else {
        return;
    };

    for (entity, mut buffer, children) in &mut buffers {
        if !buffer.dirty && !buffer.is_added() {
            continue;
        }

        buffer.rebuild(&atlas);
        commands.entity(entity).insert(Node {
            width: Val::Px(buffer.bounds.x as f32),
            height: Val::Px(buffer.bounds.y as f32),
            position_type: PositionType::Relative,
            ..default()
        });

        if let Some(children) = children {
            for child in children.iter() {
                if glyph_children.contains(child) {
                    commands.entity(child).despawn();
                }
            }
        }

        let scale = (1u32 << buffer.settings.scale_doubles) as f32;
        let child_entities: Vec<Entity> = buffer
            .glyphs
            .iter()
            .map(|glyph| {
                let color = match glyph.effects.color {
                    Some([r, g, b, a]) => Color::srgba_u8(r, g, b, a),
                    None => Color::WHITE,
                };

                let mut image = ImageNode::from_atlas_image(
                    atlas.texture.clone(),
                    TextureAtlas {
                        layout: atlas.layout.clone(),
                        index: glyph.atlas_index,
                    },
                );
                image.color = color;

                commands
                    .spawn((
                        TextGlyphChild,
                        image,
                        Visibility::Inherited,
                        Node {
                            position_type: PositionType::Absolute,
                            left: Val::Px(glyph.location.x as f32),
                            top: Val::Px(glyph.location.y as f32),
                            width: Val::Px(glyph.width as f32 * scale),
                            height: Val::Px(CELL_H as f32 * scale),
                            ..default()
                        },
                    ))
                    .id()
            })
            .collect();

        commands.entity(entity).add_children(&child_entities);
    }
}

pub fn spawn_text(
    parent: Entity,
    commands: &mut Commands,
    content: impl Into<String>,
    settings: TextBufferSettings,
) -> Entity {
    let mut buffer = TextBuffer::new(content);
    buffer.settings = settings;
    commands
        .spawn((buffer, ChildOf(parent), Node::default()))
        .id()
}
