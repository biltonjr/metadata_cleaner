//! HEIC/HEIF container editing: remove Exif, XMP and other metadata items without touching
//! the HEVC image data.
//!
//! The items live in `mdat` and are located by the `iloc` table. Cleaning drops the metadata
//! items from `iinf`, `iloc`, `iref` and `ipma`, cuts their bytes out of `mdat`, and rewrites
//! the absolute offsets of every remaining item.

use std::collections::{BTreeMap, BTreeSet};

use crate::CleanError;

type Result<T> = std::result::Result<T, CleanError>;

const BRANDS: [&[u8; 4]; 8] = [
    b"heic", b"heix", b"hevc", b"hevx", b"heim", b"heis", b"mif1", b"msf1",
];

fn invalid<T>() -> Result<T> {
    Err(CleanError::InvalidContainer)
}

fn unsupported<T>(reason: &'static str) -> Result<T> {
    Err(CleanError::UnsupportedContainer(reason))
}

#[derive(Clone, Copy, Debug)]
struct BoxRef {
    kind: [u8; 4],
    start: usize,
    payload: usize,
    end: usize,
}

struct Reader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    fn new(data: &'a [u8]) -> Self {
        Reader { data, position: 0 }
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        let end = self
            .position
            .checked_add(length)
            .filter(|&end| end <= self.data.len());
        let Some(end) = end else {
            return invalid();
        };
        let bytes = &self.data[self.position..end];
        self.position = end;
        Ok(bytes)
    }

    fn uint(&mut self, size: usize) -> Result<u64> {
        if size > 8 {
            return invalid();
        }
        Ok(self
            .take(size)?
            .iter()
            .fold(0, |value, &byte| value << 8 | u64::from(byte)))
    }

    fn cstr(&mut self) -> Result<&'a [u8]> {
        let rest = &self.data[self.position..];
        let Some(length) = rest.iter().position(|&byte| byte == 0) else {
            return invalid();
        };
        self.position += length + 1;
        Ok(&rest[..length])
    }

    fn rest(&self) -> &'a [u8] {
        &self.data[self.position..]
    }
}

fn parse_boxes(data: &[u8], start: usize, end: usize) -> Result<Vec<BoxRef>> {
    let mut boxes = Vec::new();
    let mut position = start;
    while position < end {
        let mut reader = Reader::new(&data[position..end]);
        let size = reader.uint(4)?;
        let kind: [u8; 4] = reader.take(4)?.try_into().unwrap();
        let (mut header, total) = match size {
            1 => (16, reader.uint(8)?),
            0 => (8, (end - position) as u64),
            size => (8, size),
        };
        if kind == *b"uuid" {
            header += 16;
        }
        let Ok(total) = usize::try_from(total) else {
            return invalid();
        };
        if total < header || total > end - position {
            return invalid();
        }
        boxes.push(BoxRef {
            kind,
            start: position,
            payload: position + header,
            end: position + total,
        });
        position += total;
    }
    Ok(boxes)
}

fn make_box(kind: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(payload.len() + 8);
    bytes.extend_from_slice(&((payload.len() + 8) as u32).to_be_bytes());
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(payload);
    bytes
}

fn push_uint(bytes: &mut Vec<u8>, value: u64, size: usize) {
    bytes.extend_from_slice(&value.to_be_bytes()[8 - size..]);
}

struct Infe {
    id: u32,
    kind: [u8; 4],
    content_type: Vec<u8>,
    raw: BoxRef,
}

impl Infe {
    fn is_metadata(&self) -> bool {
        matches!(&self.kind, b"Exif" | b"mime" | b"uri ")
    }
}

#[derive(Clone)]
struct Extent {
    index: u64,
    offset: u64,
    length: u64,
}

#[derive(Clone)]
struct IlocItem {
    id: u32,
    method: u8,
    reference: u16,
    base: u64,
    extents: Vec<Extent>,
}

struct Iloc {
    version: u8,
    flags: [u8; 3],
    offset_size: usize,
    length_size: usize,
    base_size: usize,
    index_size: usize,
    items: Vec<IlocItem>,
}

impl Iloc {
    fn parse(payload: &[u8]) -> Result<Iloc> {
        let mut reader = Reader::new(payload);
        let version = reader.uint(1)? as u8;
        let flags: [u8; 3] = reader.take(3)?.try_into().unwrap();
        if version > 2 {
            return unsupported("versión de iloc");
        }
        let sizes = reader.uint(2)?;
        let (offset_size, length_size) = ((sizes >> 12) as usize & 15, (sizes >> 8) as usize & 15);
        let base_size = (sizes >> 4) as usize & 15;
        let index_size = if version == 0 { 0 } else { sizes as usize & 15 };
        let count = if version < 2 {
            reader.uint(2)?
        } else {
            reader.uint(4)?
        };
        let mut items = Vec::new();
        for _ in 0..count {
            let id = reader.uint(if version < 2 { 2 } else { 4 })? as u32;
            let method = if version == 0 {
                0
            } else {
                (reader.uint(2)? & 15) as u8
            };
            let reference = reader.uint(2)? as u16;
            let base = reader.uint(base_size)?;
            let mut extents = Vec::new();
            for _ in 0..reader.uint(2)? {
                extents.push(Extent {
                    index: reader.uint(index_size)?,
                    offset: reader.uint(offset_size)?,
                    length: reader.uint(length_size)?,
                });
            }
            items.push(IlocItem {
                id,
                method,
                reference,
                base,
                extents,
            });
        }
        Ok(Iloc {
            version,
            flags,
            offset_size,
            length_size,
            base_size,
            index_size,
            items,
        })
    }

    /// The serialized size does not depend on the offset values, only on the field widths.
    fn to_box(&self) -> Vec<u8> {
        let mut payload = vec![self.version];
        payload.extend_from_slice(&self.flags);
        let sizes = (self.offset_size << 12)
            | (self.length_size << 8)
            | (self.base_size << 4)
            | self.index_size;
        push_uint(&mut payload, sizes as u64, 2);
        if self.version < 2 {
            push_uint(&mut payload, self.items.len() as u64, 2);
        } else {
            push_uint(&mut payload, self.items.len() as u64, 4);
        }
        for item in &self.items {
            push_uint(
                &mut payload,
                u64::from(item.id),
                if self.version < 2 { 2 } else { 4 },
            );
            if self.version > 0 {
                push_uint(&mut payload, u64::from(item.method), 2);
            }
            push_uint(&mut payload, u64::from(item.reference), 2);
            push_uint(&mut payload, item.base, self.base_size);
            push_uint(&mut payload, item.extents.len() as u64, 2);
            for extent in &item.extents {
                push_uint(&mut payload, extent.index, self.index_size);
                push_uint(&mut payload, extent.offset, self.offset_size);
                push_uint(&mut payload, extent.length, self.length_size);
            }
        }
        make_box(b"iloc", &payload)
    }
}

pub(crate) struct Heif<'a> {
    data: &'a [u8],
    top: Vec<BoxRef>,
    meta: BoxRef,
    children: Vec<BoxRef>,
    items: Vec<Infe>,
    iloc: Iloc,
}

/// What the container holds besides the image, without the values.
pub(crate) struct Metadata {
    /// TIFF data of each Exif item, or `None` if it could not be read.
    pub(crate) exif: Vec<Option<Vec<u8>>>,
    pub(crate) xmp: bool,
    pub(crate) icc: bool,
}

impl<'a> Heif<'a> {
    pub(crate) fn parse(data: &'a [u8]) -> Result<Heif<'a>> {
        let top = parse_boxes(data, 0, data.len())?;
        let Some(ftyp) = top.first().filter(|first| first.kind == *b"ftyp") else {
            return invalid();
        };
        let mut brands = Reader::new(&data[ftyp.payload..ftyp.end]);
        let major = brands.take(4)?;
        brands.take(4)?;
        let (compatible, _) = brands.rest().as_chunks::<4>();
        let major: &[u8; 4] = major.try_into().unwrap();
        if !std::iter::once(major)
            .chain(compatible)
            .any(|brand| BRANDS.contains(&brand))
        {
            return invalid();
        }
        if top.iter().any(|item| item.kind == *b"moov") {
            return unsupported("secuencias o animaciones HEIF");
        }
        let mut metas = top.iter().filter(|item| item.kind == *b"meta");
        let (Some(&meta), None) = (metas.next(), metas.next()) else {
            return invalid();
        };
        if meta.end - meta.payload < 4 {
            return invalid();
        }
        let children = parse_boxes(data, meta.payload + 4, meta.end)?;
        let find = |kind: &[u8; 4]| children.iter().find(|child| child.kind == *kind).copied();
        let (Some(iinf), Some(iloc)) = (find(b"iinf"), find(b"iloc")) else {
            return invalid();
        };

        let mut reader = Reader::new(&data[iinf.payload..iinf.end]);
        let version = reader.uint(1)?;
        reader.take(3)?;
        let count = reader.uint(if version == 0 { 2 } else { 4 })? as usize;
        let entries = parse_boxes(data, iinf.end - reader.rest().len(), iinf.end)?;
        if entries.len() != count || entries.iter().any(|entry| entry.kind != *b"infe") {
            return invalid();
        }
        let items = entries
            .into_iter()
            .map(|raw| parse_infe(data, raw))
            .collect::<Result<Vec<_>>>()?;
        let iloc = Iloc::parse(&data[iloc.payload..iloc.end])?;
        Ok(Heif {
            data,
            top,
            meta,
            children,
            items,
            iloc,
        })
    }

    fn child(&self, kind: &[u8; 4]) -> Option<BoxRef> {
        self.children
            .iter()
            .find(|child| child.kind == *kind)
            .copied()
    }

    /// Concatenated bytes of an item, or `None` when it is missing or out of range.
    fn item_data(&self, id: u32) -> Option<Vec<u8>> {
        let item = self.iloc.items.iter().find(|item| item.id == id)?;
        let idat = self.child(b"idat");
        let mut bytes = Vec::new();
        for extent in &item.extents {
            let start = item.base.checked_add(extent.offset)?;
            let end = start.checked_add(extent.length)?;
            let (source, start, end) = match item.method {
                0 => (
                    self.data,
                    usize::try_from(start).ok()?,
                    usize::try_from(end).ok()?,
                ),
                1 => {
                    let idat = idat?;
                    (
                        &self.data[idat.payload..idat.end],
                        usize::try_from(start).ok()?,
                        usize::try_from(end).ok()?,
                    )
                }
                _ => return None,
            };
            bytes.extend_from_slice(source.get(start..end)?);
        }
        Some(bytes)
    }

    pub(crate) fn metadata(&self) -> Metadata {
        let mut metadata = Metadata {
            exif: Vec::new(),
            xmp: false,
            icc: self.has_icc(),
        };
        for item in &self.items {
            match &item.kind {
                b"Exif" => metadata.exif.push(self.item_data(item.id).and_then(|data| {
                    // A 4-byte offset precedes the TIFF header, which is usually at zero.
                    let offset = u32::from_be_bytes(data.get(..4)?.try_into().ok()?) as usize;
                    data.get(4usize.checked_add(offset)?..).map(<[u8]>::to_vec)
                })),
                b"mime" => {
                    metadata.xmp |= item.content_type.starts_with(b"application/rdf+xml");
                }
                _ => {}
            }
        }
        metadata
    }

    fn has_icc(&self) -> bool {
        let Some(iprp) = self.child(b"iprp") else {
            return false;
        };
        let Ok(parts) = parse_boxes(self.data, iprp.payload, iprp.end) else {
            return false;
        };
        parts
            .iter()
            .filter(|part| part.kind == *b"ipco")
            .filter_map(|ipco| parse_boxes(self.data, ipco.payload, ipco.end).ok())
            .flatten()
            .any(|property| {
                property.kind == *b"colr"
                    && matches!(
                        self.data.get(property.payload..property.payload + 4),
                        Some(b"prof" | b"rICC")
                    )
            })
    }

    /// Bytes of every item that is not metadata, keyed by item ID.
    fn image_payloads(&self) -> BTreeMap<u32, Option<Vec<u8>>> {
        self.items
            .iter()
            .filter(|item| !item.is_metadata())
            .map(|item| (item.id, self.item_data(item.id)))
            .collect()
    }
}

fn parse_infe(data: &[u8], raw: BoxRef) -> Result<Infe> {
    let mut reader = Reader::new(&data[raw.payload..raw.end]);
    let version = reader.uint(1)?;
    reader.take(3)?;
    if version < 2 {
        return unsupported("versión de infe");
    }
    let id = reader.uint(if version == 2 { 2 } else { 4 })? as u32;
    reader.uint(2)?;
    let kind: [u8; 4] = reader.take(4)?.try_into().unwrap();
    reader.cstr()?;
    let content_type = if kind == *b"mime" {
        reader.cstr()?.to_vec()
    } else {
        Vec::new()
    };
    Ok(Infe {
        id,
        kind,
        content_type,
        raw,
    })
}

pub(crate) fn clean(input: &[u8]) -> Result<Vec<u8>> {
    let heif = Heif::parse(input)?;
    let dropped: BTreeSet<u32> = heif
        .items
        .iter()
        .filter(|item| item.is_metadata())
        .map(|item| item.id)
        .collect();

    // Byte ranges to cut: metadata item data and padding boxes.
    let mut removed: Vec<(usize, usize)> = Vec::new();
    let mdats: Vec<(usize, usize)> = heif
        .top
        .iter()
        .filter(|item| item.kind == *b"mdat")
        .map(|item| (item.payload, item.end))
        .collect();
    for item in &heif.iloc.items {
        for extent in &item.extents {
            if extent.length == 0 {
                return unsupported("extensiones iloc de longitud cero");
            }
        }
        if !dropped.contains(&item.id) {
            continue;
        }
        if item.method != 0 {
            return unsupported("metadatos almacenados fuera de mdat");
        }
        for extent in &item.extents {
            let (Some(start), Some(end)) = (
                item.base.checked_add(extent.offset),
                item.base
                    .checked_add(extent.offset)
                    .and_then(|start| start.checked_add(extent.length)),
            ) else {
                return invalid();
            };
            let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
                return invalid();
            };
            if !mdats.iter().any(|&(from, to)| from <= start && end <= to) {
                return invalid();
            }
            removed.push((start, end));
        }
    }
    for top in &heif.top {
        if matches!(&top.kind, b"free" | b"skip") {
            removed.push((top.start, top.end));
        }
    }

    // Rebuild the meta children that mention the dropped items.
    let mut new_children: Vec<Option<Vec<u8>>> = Vec::new();
    for child in &heif.children {
        let rebuilt = match &child.kind {
            b"iinf" => Some(rebuild_iinf(&heif, &dropped)),
            b"iloc" => None,
            b"iref" => Some(rebuild_iref(input, *child, &dropped)?),
            b"iprp" => Some(rebuild_iprp(input, *child, &dropped)?),
            b"free" | b"skip" => continue,
            b"pitm" if pitm_is_dropped(input, *child, &dropped)? => {
                return unsupported("el elemento principal es un metadato");
            }
            _ => Some(input[child.start..child.end].to_vec()),
        };
        new_children.push(rebuilt);
    }
    let assemble = |iloc: &Iloc| {
        let mut payload = input[heif.meta.payload..heif.meta.payload + 4].to_vec();
        for child in &new_children {
            match child {
                Some(bytes) => payload.extend_from_slice(bytes),
                None => payload.extend_from_slice(&iloc.to_box()),
            }
        }
        make_box(b"meta", &payload)
    };
    let mut iloc = Iloc {
        version: heif.iloc.version,
        flags: heif.iloc.flags,
        offset_size: heif.iloc.offset_size,
        length_size: heif.iloc.length_size,
        base_size: heif.iloc.base_size,
        index_size: heif.iloc.index_size,
        items: heif
            .iloc
            .items
            .iter()
            .filter(|item| !dropped.contains(&item.id))
            .cloned()
            .collect(),
    };
    let meta_old = heif.meta.end - heif.meta.start;
    let meta_len = assemble(&iloc).len();
    if meta_len > meta_old {
        return invalid();
    }
    removed.push((heif.meta.start + meta_len, heif.meta.end));
    removed.sort_unstable();
    if removed.windows(2).any(|pair| pair[0].1 > pair[1].0) {
        return unsupported("elementos que comparten datos");
    }

    // Kept data must not overlap anything that is cut, then offsets shift past removed bytes.
    let shift = |position: usize| {
        position
            - removed
                .iter()
                .take_while(|range| range.1 <= position)
                .map(|range| range.1 - range.0)
                .sum::<usize>()
    };
    for item in &mut iloc.items {
        if item.method != 0 {
            continue;
        }
        if iloc.offset_size == 0 {
            return unsupported("iloc sin campo de desplazamiento");
        }
        let limit = if iloc.offset_size >= 8 {
            u64::MAX
        } else {
            (1 << (8 * iloc.offset_size)) - 1
        };
        for extent in &mut item.extents {
            let start = item.base.checked_add(extent.offset);
            let end = start.and_then(|start| start.checked_add(extent.length));
            let (Some(start), Some(end)) = (start, end) else {
                return invalid();
            };
            let (Ok(start), Ok(end)) = (usize::try_from(start), usize::try_from(end)) else {
                return invalid();
            };
            if end > input.len() || removed.iter().any(|range| start < range.1 && range.0 < end) {
                return invalid();
            }
            extent.offset = shift(start) as u64;
            if extent.offset > limit {
                return unsupported("desplazamiento fuera de rango");
            }
        }
        item.base = 0;
    }

    let mut output = Vec::with_capacity(input.len());
    for top in &heif.top {
        match &top.kind {
            b"meta" => output.extend_from_slice(&assemble(&iloc)),
            b"free" | b"skip" => {}
            b"mdat" => write_mdat(input, *top, &removed, &mut output)?,
            _ => output.extend_from_slice(&input[top.start..top.end]),
        }
    }

    // The image bytes of every kept item must be identical in the result.
    let cleaned = Heif::parse(&output)?;
    let kept = cleaned.image_payloads();
    let mut expected = heif.image_payloads();
    expected.retain(|id, _| !dropped.contains(id));
    if kept != expected
        || kept.values().any(Option::is_none)
        || cleaned.items.iter().any(Infe::is_metadata)
    {
        return Err(CleanError::UnexpectedOutput);
    }
    Ok(output)
}

fn pitm_is_dropped(input: &[u8], pitm: BoxRef, dropped: &BTreeSet<u32>) -> Result<bool> {
    let mut reader = Reader::new(&input[pitm.payload..pitm.end]);
    let version = reader.uint(1)?;
    reader.take(3)?;
    let id = reader.uint(if version == 0 { 2 } else { 4 })? as u32;
    Ok(dropped.contains(&id))
}

fn write_mdat(
    input: &[u8],
    mdat: BoxRef,
    removed: &[(usize, usize)],
    output: &mut Vec<u8>,
) -> Result<()> {
    let inside: Vec<_> = removed
        .iter()
        .filter(|range| mdat.payload <= range.0 && range.1 <= mdat.end)
        .collect();
    let cut: usize = inside.iter().map(|range| range.1 - range.0).sum();
    let header = &input[mdat.start..mdat.payload];
    let size = u32::from_be_bytes(header[..4].try_into().unwrap());
    let mut header = header.to_vec();
    match size {
        0 => {}
        1 => {
            let total = (mdat.end - mdat.start - cut) as u64;
            header[8..16].copy_from_slice(&total.to_be_bytes());
        }
        _ => {
            let Ok(total) = u32::try_from(mdat.end - mdat.start - cut) else {
                return invalid();
            };
            header[..4].copy_from_slice(&total.to_be_bytes());
        }
    }
    output.extend_from_slice(&header);
    let mut position = mdat.payload;
    for range in inside {
        output.extend_from_slice(&input[position..range.0]);
        position = range.1;
    }
    output.extend_from_slice(&input[position..mdat.end]);
    Ok(())
}

fn rebuild_iinf(heif: &Heif, dropped: &BTreeSet<u32>) -> Vec<u8> {
    let iinf = heif.child(b"iinf").unwrap();
    let version = heif.data[iinf.payload];
    let kept: Vec<_> = heif
        .items
        .iter()
        .filter(|item| !dropped.contains(&item.id))
        .collect();
    let mut payload = heif.data[iinf.payload..iinf.payload + 4].to_vec();
    push_uint(
        &mut payload,
        kept.len() as u64,
        if version == 0 { 2 } else { 4 },
    );
    for item in kept {
        payload.extend_from_slice(&heif.data[item.raw.start..item.raw.end]);
    }
    make_box(b"iinf", &payload)
}

fn rebuild_iref(input: &[u8], iref: BoxRef, dropped: &BTreeSet<u32>) -> Result<Vec<u8>> {
    let version = *input
        .get(iref.payload)
        .ok_or(CleanError::InvalidContainer)?;
    let size = if version == 0 { 2 } else { 4 };
    let mut payload = input
        .get(iref.payload..iref.payload + 4)
        .ok_or(CleanError::InvalidContainer)?
        .to_vec();
    for reference in parse_boxes(input, iref.payload + 4, iref.end)? {
        let mut reader = Reader::new(&input[reference.payload..reference.end]);
        let from = reader.uint(size)? as u32;
        let count = reader.uint(2)?;
        let targets = (0..count)
            .map(|_| reader.uint(size).map(|id| id as u32))
            .collect::<Result<Vec<_>>>()?;
        let targets: Vec<_> = targets
            .into_iter()
            .filter(|id| !dropped.contains(id))
            .collect();
        if dropped.contains(&from) || targets.is_empty() {
            continue;
        }
        let mut body = Vec::new();
        push_uint(&mut body, u64::from(from), size);
        push_uint(&mut body, targets.len() as u64, 2);
        for id in targets {
            push_uint(&mut body, u64::from(id), size);
        }
        payload.extend_from_slice(&make_box(&reference.kind, &body));
    }
    Ok(make_box(b"iref", &payload))
}

fn rebuild_iprp(input: &[u8], iprp: BoxRef, dropped: &BTreeSet<u32>) -> Result<Vec<u8>> {
    let mut payload = Vec::new();
    for part in parse_boxes(input, iprp.payload, iprp.end)? {
        if part.kind == *b"ipma" {
            payload.extend_from_slice(&rebuild_ipma(input, part, dropped)?);
        } else {
            payload.extend_from_slice(&input[part.start..part.end]);
        }
    }
    Ok(make_box(b"iprp", &payload))
}

fn rebuild_ipma(input: &[u8], ipma: BoxRef, dropped: &BTreeSet<u32>) -> Result<Vec<u8>> {
    let mut reader = Reader::new(&input[ipma.payload..ipma.end]);
    let version = reader.uint(1)?;
    let flags = reader.uint(3)?;
    let count = reader.uint(4)?;
    let id_size = if version < 1 { 2 } else { 4 };
    let association_size = if flags & 1 == 1 { 2 } else { 1 };
    let mut entries = Vec::new();
    for _ in 0..count {
        let id = reader.uint(id_size)?;
        let associations = reader.uint(1)? as usize;
        let bytes = reader.take(associations * association_size)?;
        if !dropped.contains(&(id as u32)) {
            entries.push((id, associations, bytes));
        }
    }
    let mut payload = vec![version as u8];
    push_uint(&mut payload, flags, 3);
    push_uint(&mut payload, entries.len() as u64, 4);
    for (id, associations, bytes) in entries {
        push_uint(&mut payload, id, id_size);
        payload.push(associations as u8);
        payload.extend_from_slice(bytes);
    }
    payload.extend_from_slice(reader.rest());
    Ok(make_box(b"ipma", &payload))
}
