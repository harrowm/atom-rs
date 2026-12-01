//! The Atom's memory map: which chip or memory answers at each address.
//!
//! ```text
//! 0000-09FF  RAM (zero page, stack, OS workspace, then the RAM expansion)
//! 0B00-7FFF  RAM (about 31K in all; `RamPreset::With16KExpansion` is the smaller
//!            25K Atom with RAM only at 0000-03FF and 2000-7FFF)
//! 8000-9FFF  Video RAM, read by the 6847
//! 0A00-0AFF  8271 disk controller (only when the disk interface is fitted)
//! A000-AFFF  Utility ROM socket
//! B000-B3FF  8255 PPI  (keyboard, video mode, speaker, tape)
//! B400-B7FF  AtoMMC (only its joystick/port commands are emulated)
//! B800-BBFF  6522 VIA
//! BC00-BFFF  Other expansion (not emulated yet)
//! C000-CFFF  BASIC ROM
//! D000-DFFF  Floating point ROM
//! E000-EFFF  Disk ROM socket
//! F000-FFFF  MOS kernel ROM
//! ```
//!
//! This follows Atomulator. Anything not listed is "unmapped": writes do
//! nothing and reads return the high byte of the address (the value left
//! floating on the data bus, which Atomulator mimics).

use std::ops::Range;

use serde::{Deserialize, Serialize};

use super::ramrom::RamRomBoard;

/// The five 4 KiB ROM sockets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RomSlot {
    /// `A000-AFFF`
    Utility,
    /// `C000-CFFF`
    Basic,
    /// `D000-DFFF`
    FloatingPoint,
    /// `E000-EFFF`
    Disk,
    /// `F000-FFFF`
    Kernel,
}

impl RomSlot {
    pub const ALL: [RomSlot; 5] = [
        RomSlot::Utility,
        RomSlot::Basic,
        RomSlot::FloatingPoint,
        RomSlot::Disk,
        RomSlot::Kernel,
    ];

    fn index(self) -> usize {
        self as usize
    }
}

pub const ROM_SIZE: usize = 0x1000;

/// What a given address is connected to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Region {
    Ram,
    VideoRam,
    Fdc,
    AtoMmc,
    Sid,
    /// The WD1770 disk controller's registers (`BC10-BC14`), with GDOS.
    Gdos1770,
    /// The RAM/ROM board's three registers (`BFFD-BFFF`) and the rest of that page.
    RamRom,
    Ppi,
    Via,
    Rom(RomSlot),
    Unmapped,
}

/// Where the SID sound card is mapped. Two positions are in use, and software
/// is written for one or the other: the archive has two copies of its SID tunes
/// (`ASA/SID/ATOMSID` for `BDC0`, `ASA/SID/DAVESID` for `9FC0`), and its manual
/// page for the SID registers says "`#BDC0-#BDDC` or `#9FC0-#9FDC`".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidAddress {
    /// `BDC0-BDDF`, in the Atom's I/O page: the AtomSID card, the
    /// AtomGodilVideo board and Atomulator.
    #[default]
    Bdc0,
    /// `9FC0-9FDF`, in the top of the video RAM space (which has nothing else
    /// there): the position the archive's `DAVESID` tunes expect.
    NineFc0,
}

impl SidAddress {
    pub const ALL: [SidAddress; 2] = [SidAddress::Bdc0, SidAddress::NineFc0];

    /// The address of the first of the card's 32 registers.
    pub fn first(self) -> u16 {
        match self {
            SidAddress::Bdc0 => 0xBDC0,
            SidAddress::NineFc0 => 0x9FC0,
        }
    }

    /// Does the card answer at this address?
    pub fn contains(self, addr: u16) -> bool {
        (self.first()..self.first() + 32).contains(&addr)
    }

    /// How it is named in the menu.
    pub fn label(self) -> &'static str {
        match self {
            SidAddress::Bdc0 => "BDC0-BDDF (AtomSID, GODIL, Atomulator)",
            SidAddress::NineFc0 => "9FC0-9FDF (the archive's DAVESID tunes)",
        }
    }
}

/// How much RAM the Atom has: the six configurations Atomulator offers, from
/// a bare machine to one with every expansion fitted.
///
/// The Atom's own RAM was 1K at the bottom of memory plus 5K on the
/// motherboard; the disk system added 3K, and a RAM expansion board 16K more.
/// Everything in `0000-7FFF` that has no RAM reads as open bus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum RamPreset {
    /// 1K at `0000`. Programs end up in the spare video RAM.
    Minimal,
    /// 1K, and the 5K on the motherboard at `2800`.
    MotherboardOnly,
    /// 1K, 6K on the motherboard and the 3K the disk system adds (`2000-3FFF`).
    WithDiskRam,
    /// ...and a 16K expansion (`4000-7FFF`). Atomulator's default without the
    /// RAM/ROM board.
    With16KExpansion,
    /// ...and the low pages `0400-1FFF`, except `0A00` where the disk
    /// controller is: 22K of expansion. Enough for software such as Chuckie
    /// Egg, which keeps its variables in `0400-07FF`. This is the default.
    #[default]
    With22KExpansion,
    /// Everything from `0000` to `7FFF`, including `0A00`. What a machine with
    /// an AtoMMC (and so no floppy controller) has.
    With23KExpansion,
}

impl RamPreset {
    pub const ALL: [RamPreset; 6] = [
        RamPreset::Minimal,
        RamPreset::MotherboardOnly,
        RamPreset::WithDiskRam,
        RamPreset::With16KExpansion,
        RamPreset::With22KExpansion,
        RamPreset::With23KExpansion,
    ];

    /// How it is named in the menu (Atomulator's wording).
    pub fn label(self) -> &'static str {
        match self {
            RamPreset::Minimal => "Minimum 1K in base",
            RamPreset::MotherboardOnly => "1K in base + 5K",
            RamPreset::WithDiskRam => "6K on motherboard + 3K DOS",
            RamPreset::With16KExpansion => "6K motherboard + 3K DOS + 16K expansion",
            RamPreset::With22KExpansion => "6K motherboard + 3K DOS + 22K expansion (hole at 0A00)",
            RamPreset::With23KExpansion => "6K motherboard + 3K DOS + 23K expansion",
        }
    }

    /// Which parts of `0000-7FFF` have RAM chips fitted.
    // Some of these really are a list with one range in it.
    #[allow(clippy::single_range_in_vec_init)]
    fn ranges(self) -> &'static [Range<u16>] {
        match self {
            RamPreset::Minimal => &[0x0000..0x0400],
            RamPreset::MotherboardOnly => &[0x0000..0x0400, 0x2800..0x3C00],
            RamPreset::WithDiskRam => &[0x0000..0x0400, 0x2000..0x4000],
            RamPreset::With16KExpansion => &[0x0000..0x0400, 0x2000..0x8000],
            RamPreset::With22KExpansion => &[0x0000..0x0A00, 0x0B00..0x8000],
            RamPreset::With23KExpansion => &[0x0000..0x8000],
        }
    }

    fn contains(self, addr: u16) -> bool {
        self.ranges().iter().any(|range| range.contains(&addr))
    }
}

/// The biggest video RAM: the whole `8000-9FFF` window.
pub const MAX_VIDEO_RAM_KB: u8 = 8;

/// The video RAM window.
const VIDEO_RAM: Range<u16> = 0x8000..0xA000;

/// What the RAM holds when the Atom is switched on: zeros, except the four
/// bytes of BASIC's `RND` seed.
///
/// Atom BASIC keeps its `RND` seed in the zero page (`08-0B`) and never sets
/// it, relying on the junk a real machine's RAM powers up with: a programme
/// like Acornsoft's Asteroids, which places its rocks with `RND`, gets none at
/// all if the seed starts as zero. A fixed pseudo-random seed gives the same
/// "random" numbers on every run, so the emulator stays repeatable.
///
/// The rest is deliberately zero, as in Atomulator, which the ROMs are
/// known to work with. The AtoMMC ROM, for one, keeps its current ROM bank in
/// `$FD` and assumes it starts at 0: filled with junk, SDDOS's vectors were
/// saved as living in a nonsense bank, and every `*` command after a blank
/// BASIC statement then ran the wrong ROM (Chuckie Egg's loader, which has such
/// lines, failed that way).
fn power_on_ram() -> [u8; 0x10000] {
    let mut ram = [0; 0x10000];
    let mut state: u32 = 0x2545_F491;
    for byte in &mut ram[RND_SEED] {
        // xorshift32: a few shifts and xors give a decent scramble.
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = (state >> 24) as u8;
    }
    ram
}

/// Where Atom BASIC keeps its `RND` seed.
const RND_SEED: Range<usize> = 0x08..0x0C;

#[derive(Clone, Debug)]
pub struct Memory {
    /// All of the RAM, video RAM included, as one 64 KiB array. Only the
    /// addresses that [`Memory::region`] says are RAM are ever used.
    pub ram: Box<[u8; 0x10000]>,
    roms: [Option<Box<[u8; ROM_SIZE]>>; 5],
    preset: RamPreset,
    /// Is the disk interface fitted? (True once a disk ROM is loaded.)
    disk_interface_fitted: bool,
    /// Is a SID sound card fitted? Atomulator has one by default, so it is here
    /// too; programs that do not use it never notice.
    sid_fitted: bool,
    /// Where the SID card answers (see [`SidAddress`]).
    sid_address: SidAddress,
    /// The Ramoth RAM/ROM board, if fitted. It takes over the ROM sockets, the
    /// page at `0A00` and the top of the I/O page (see [`RamRomBoard`]).
    board: Option<RamRomBoard>,
    /// How much of the video RAM window (`8000-9FFF`) has RAM behind it, in
    /// K (1 to 8). Beyond it nothing answers.
    video_ram_kb: u8,
    /// The GDOS ROM, if the GDOS disk system is fitted (see [`GdosRom`]).
    gdos: Option<GdosRom>,

    // ---- The speed-up tables (see `rebuild_tables`) -------------------------------
    //
    // The CPU asks "who answers at this address?" on every clock cycle, and the
    // honest answer ([`Memory::region_exact`]) is a long chain of tests: is the
    // SID card here, is the floppy controller here, is it RAM, is it video RAM,
    // and so on. Profiling showed that chain, and the ROM lookup behind it,
    // took about a third of the whole emulator's time. But the answer only
    // changes when the machine is *reconfigured* (a RAM size chosen, a card
    // fitted, the RAM/ROM board's registers written), which is rare next to the
    // millions of accesses a second. So the answers are worked out once, when
    // the configuration changes, and kept in these two tables:
    //
    /// One entry for each of the 256 pages of 256 bytes in the 64K address space:
    /// `pages[a >> 8]` is the [`Region`] that answers every address in page `a`.
    /// `None` marks the few pages split between two devices (the 32 SID
    /// registers sit inside a page of video RAM or I/O; the WD1770's five
    /// registers inside the page of the RAM/ROM board), which still have to be
    /// worked out address by address.
    ///
    /// Everything that changes what the answers are goes through a method of
    /// this struct that calls [`Memory::rebuild_tables`] afterwards; that is why
    /// the fields above are private. A test compares the table with
    /// `region_exact` for many configurations.
    pages: [Option<Region>; 256],
    /// The bytes the five ROM sockets currently show, so a ROM read is one
    /// array lookup: `rom_view[slot][offset]`. It takes whatever the RAM/ROM
    /// board, the GDOS bank or the fitted ROM says, worked out by
    /// `read_rom_exact`, and is rebuilt together with `pages`. (The board's RAM
    /// in the utility socket is not copied here: it is live RAM, so
    /// `utility_is_ram` sends those reads to the RAM itself.)
    rom_view: Box<[[u8; ROM_SIZE]; 5]>,
    /// Does the RAM/ROM board show RAM (not a ROM bank) in the utility socket?
    utility_is_ram: bool,
}

/// The GDOS/ADOS 2015 disk ROM: sixteen 4K banks, one of which shows in the
/// disk ROM socket at `E000`. (Atomulator chooses the bank from its menu, and
/// so do we.)
#[derive(Clone, Debug)]
struct GdosRom {
    image: Box<[u8; GDOS_IMAGE_SIZE]>,
    bank: u8,
}

/// Sixteen 4K banks.
pub const GDOS_IMAGE_SIZE: usize = 0x10000;
pub const GDOS_BANKS: u8 = 16;

impl Memory {
    pub fn new(preset: RamPreset) -> Self {
        let mut memory = Memory {
            ram: Box::new(power_on_ram()),
            roms: Default::default(),
            preset,
            disk_interface_fitted: false,
            sid_fitted: true,
            sid_address: SidAddress::default(),
            board: None,
            video_ram_kb: MAX_VIDEO_RAM_KB,
            gdos: None,
            pages: [None; 256],
            rom_view: Box::new([[0; ROM_SIZE]; 5]),
            utility_is_ram: false,
        };
        memory.rebuild_tables();
        memory
    }

    /// Fit a different amount of RAM.
    pub fn set_ram_preset(&mut self, preset: RamPreset) {
        self.preset = preset;
        self.rebuild_tables();
    }

    pub fn disk_interface_fitted(&self) -> bool {
        self.disk_interface_fitted
    }

    pub fn set_disk_interface_fitted(&mut self, fitted: bool) {
        self.disk_interface_fitted = fitted;
        self.rebuild_tables();
    }

    pub fn sid_fitted(&self) -> bool {
        self.sid_fitted
    }

    pub fn set_sid_fitted(&mut self, fitted: bool) {
        self.sid_fitted = fitted;
        self.rebuild_tables();
    }

    pub fn sid_address(&self) -> SidAddress {
        self.sid_address
    }

    pub fn set_sid_address(&mut self, address: SidAddress) {
        self.sid_address = address;
        self.rebuild_tables();
    }

    /// The RAM/ROM board, if one is fitted.
    pub fn board(&self) -> Option<&RamRomBoard> {
        self.board.as_ref()
    }

    /// Fit the RAM/ROM board, or take it out.
    pub fn set_board(&mut self, board: Option<RamRomBoard>) {
        self.board = board;
        self.rebuild_tables();
    }

    /// Change the fitted board (its registers or jumpers); does nothing, and
    /// returns `None`, if there is none. The only way to change a board, so the
    /// tables are never left describing the old one.
    pub fn edit_board<R>(&mut self, change: impl FnOnce(&mut RamRomBoard) -> R) -> Option<R> {
        let result = self.board.as_mut().map(change);
        self.rebuild_tables();
        result
    }

    /// The CPU wrote to the board's registers (`BFFD-BFFF`). In BBC mode the
    /// board also copies two ROMs into RAM, so that is redone.
    pub fn write_board_register(&mut self, addr: u16, value: u8) {
        self.edit_board(|board| board.write_register(addr, value));
        self.load_bbc_ram();
    }

    pub fn ram_preset(&self) -> RamPreset {
        self.preset
    }

    /// Fit 1 to 8K of video RAM (more or less is clamped). Which video modes
    /// the picture can show depends on it: the text screen needs half a K,
    /// the biggest graphics mode 6K.
    pub fn set_video_ram_kb(&mut self, kb: u8) {
        self.video_ram_kb = kb.clamp(1, MAX_VIDEO_RAM_KB);
        self.rebuild_tables();
    }

    pub fn video_ram_kb(&self) -> u8 {
        self.video_ram_kb
    }

    /// The first address above the video RAM that is fitted.
    fn video_ram_top(&self) -> u16 {
        0x8000 + u16::from(self.video_ram_kb) * 0x400
    }

    pub fn load_rom(&mut self, slot: RomSlot, data: &[u8]) -> Result<(), String> {
        let contents: [u8; ROM_SIZE] = data
            .try_into()
            .map_err(|_| format!("{slot:?} ROM must be {ROM_SIZE} bytes, got {}", data.len()))?;
        self.roms[slot.index()] = Some(Box::new(contents));
        self.rebuild_tables();
        Ok(())
    }

    /// A write into a ROM socket. Normally it goes nowhere, but with the
    /// board's RAM switched into the utility block it changes that RAM.
    pub fn write_rom_area(&mut self, slot: RomSlot, addr: u16, value: u8) {
        let ram_is_mapped = self
            .board
            .as_ref()
            .is_some_and(|board| board.utility_block_is_ram());
        if slot == RomSlot::Utility && ram_is_mapped {
            self.ram[utility_ram_address(addr)] = value;
        }
    }

    /// Decode an address into the device that answers it: one look in the
    /// table of pages (see `pages`), or the full decoding for the few pages
    /// that are split between devices.
    #[inline]
    pub fn region(&self, addr: u16) -> Region {
        match self.pages[usize::from(addr >> 8)] {
            Some(region) => region,
            None => self.region_exact(addr),
        }
    }

    /// The full decoding, which the table is built from: the one place that
    /// says what is where. (Slow, because it tests every possibility in turn.)
    pub(crate) fn region_exact(&self, addr: u16) -> Region {
        match addr {
            // The SID card is decoded ahead of everything else it might overlap:
            // at 9FC0 it shadows the top of the video RAM space.
            a if self.sid_fitted && self.sid_address.contains(a) => Region::Sid,
            // With the RAM/ROM board its flags decide whether 0A00 is RAM or the
            // floppy controller, whatever the RAM layout says.
            0x0A00..=0x0AFF if self.board_selects_floppy_controller() => Region::Fdc,
            0x0000..=0x7FFF if self.preset.contains(addr) => Region::Ram,
            0x0A00..=0x0AFF if self.board.is_none() && self.disk_interface_fitted => Region::Fdc,
            a if VIDEO_RAM.contains(&a) && a < self.video_ram_top() => Region::VideoRam,
            0xA000..=0xAFFF => Region::Rom(RomSlot::Utility),
            0xB000..=0xB3FF => Region::Ppi,
            0xB400..=0xB7FF => Region::AtoMmc,
            0xB800..=0xBBFF => Region::Via,
            0xBC10..=0xBC14 if self.gdos.is_some() => Region::Gdos1770,
            0xBC00..=0xBFFF if self.board.is_some() => Region::RamRom,
            0xC000..=0xCFFF => Region::Rom(RomSlot::Basic),
            0xD000..=0xDFFF => Region::Rom(RomSlot::FloatingPoint),
            0xE000..=0xEFFF => Region::Rom(RomSlot::Disk),
            0xF000..=0xFFFF => Region::Rom(RomSlot::Kernel),
            _ => Region::Unmapped,
        }
    }

    /// Fit the GDOS disk system: `image` is the 64K ROM, 16 banks of 4K.
    pub fn install_gdos(&mut self, image: &[u8]) -> Result<(), String> {
        let image: Box<[u8; GDOS_IMAGE_SIZE]> = Box::<[u8]>::from(image)
            .try_into()
            .map_err(|_| format!("the GDOS ROM must be {GDOS_IMAGE_SIZE} bytes"))?;
        self.gdos = Some(GdosRom { image, bank: 0 });
        self.rebuild_tables();
        Ok(())
    }

    pub fn remove_gdos(&mut self) {
        self.gdos = None;
        self.rebuild_tables();
    }

    pub fn gdos_fitted(&self) -> bool {
        self.gdos.is_some()
    }

    /// Choose which of the GDOS ROM's banks is in the socket.
    pub fn set_gdos_bank(&mut self, bank: u8) {
        if let Some(gdos) = &mut self.gdos {
            gdos.bank = bank % GDOS_BANKS;
        }
        self.rebuild_tables();
    }

    pub fn gdos_bank(&self) -> u8 {
        self.gdos.as_ref().map_or(0, |gdos| gdos.bank)
    }

    /// In BBC mode the board copies two ROMs into RAM at `6000` and `7000`.
    /// Call whenever the board's registers (or jumpers) may have changed, and
    /// on a reset.
    pub fn load_bbc_ram(&mut self) {
        if let Some(board) = &self.board
            && board.bbc_mode()
        {
            let (at_6000, at_7000) = board.bbc_ram_images();
            self.ram[0x6000..0x7000].copy_from_slice(at_6000);
            self.ram[0x7000..0x8000].copy_from_slice(at_7000);
        }
    }

    fn board_selects_floppy_controller(&self) -> bool {
        self.disk_interface_fitted
            && self
                .board
                .as_ref()
                .is_some_and(|board| !board.page_a_is_ram())
    }

    /// Read a byte from a ROM socket; an empty socket reads as open bus.
    ///
    /// With the RAM/ROM board fitted it supplies most of the sockets: see
    /// [`RamRomBoard::read_rom`]. A socket it leaves alone reads what is
    /// fitted in it.
    #[inline]
    pub fn read_rom(&self, slot: RomSlot, addr: u16) -> u8 {
        if self.utility_is_ram && slot == RomSlot::Utility {
            return self.ram[utility_ram_address(addr)];
        }
        self.rom_view[slot.index()][usize::from(addr) & (ROM_SIZE - 1)]
    }

    /// What a ROM socket shows, worked out from the board, GDOS and the fitted
    /// ROM. The table `rom_view` is built from this.
    fn read_rom_exact(&self, slot: RomSlot, addr: u16) -> u8 {
        if let Some(board) = &self.board {
            if slot == RomSlot::Utility && board.utility_block_is_ram() {
                return self.ram[utility_ram_address(addr)];
            }
            if let Some(byte) = board.read_rom(slot, addr) {
                return byte;
            }
        }
        // With the GDOS disk system, its ROM is the disk ROM.
        if slot == RomSlot::Disk
            && self.board.is_none()
            && let Some(gdos) = &self.gdos
        {
            return gdos.image[usize::from(gdos.bank) * ROM_SIZE + usize::from(addr) % ROM_SIZE];
        }
        match &self.roms[slot.index()] {
            Some(rom) => rom[addr as usize & (ROM_SIZE - 1)],
            None => open_bus(addr),
        }
    }

    /// Work out the tables `pages` and `rom_view` again from the full decoding.
    /// Called after anything that changes what is where, which is every setter
    /// in this struct: RAM size, video RAM size, the SID card and its address,
    /// the disk interface, a ROM loaded, GDOS and its bank, and the RAM/ROM
    /// board and its registers. It costs a few thousand operations, and
    /// those changes are rare next to the accesses it speeds up.
    fn rebuild_tables(&mut self) {
        for page in 0..=255u16 {
            let first = page << 8;
            // A page is "split" if two devices share it: the SID card's 32
            // registers (inside a page that is otherwise something else), or
            // the WD1770's five registers inside the board's page `BC00`.
            let sid_splits = self.sid_fitted && self.sid_address.first() >> 8 == page;
            let gdos_splits = self.gdos.is_some() && page == 0xBC;
            self.pages[usize::from(page)] = if sid_splits || gdos_splits {
                None
            } else {
                Some(self.region_exact(first))
            };
        }
        self.utility_is_ram = self
            .board
            .as_ref()
            .is_some_and(|board| board.utility_block_is_ram());
        // Where each socket sits in the address space: only used here, to
        // ask the full decoding what is visible in it.
        let socket_start = |slot: RomSlot| -> u16 {
            match slot {
                RomSlot::Utility => 0xA000,
                RomSlot::Basic => 0xC000,
                RomSlot::FloatingPoint => 0xD000,
                RomSlot::Disk => 0xE000,
                RomSlot::Kernel => 0xF000,
            }
        };
        for slot in RomSlot::ALL {
            for offset in 0..ROM_SIZE {
                let addr = socket_start(slot) + offset as u16;
                self.rom_view[slot.index()][offset] = self.read_rom_exact(slot, addr);
            }
        }
    }
}

/// The RAM that the board maps into the utility block `A000-AFFF` is the RAM
/// at `7000-7FFF`: the byte at `A123` is the one at `7123`.
fn utility_ram_address(addr: u16) -> usize {
    0x7000 + (usize::from(addr) & 0x0FFF)
}

/// The value seen when nothing drives the data bus.
pub fn open_bus(addr: u16) -> u8 {
    (addr >> 8) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_main_regions() {
        let memory = Memory::new(RamPreset::With16KExpansion);
        assert_eq!(memory.region(0x0000), Region::Ram);
        assert_eq!(memory.region(0x03FF), Region::Ram);
        assert_eq!(memory.region(0x0400), Region::Unmapped);
        assert_eq!(memory.region(0x2000), Region::Ram);
        assert_eq!(memory.region(0x8000), Region::VideoRam);
        assert_eq!(memory.region(0xB002), Region::Ppi);
        assert_eq!(memory.region(0xB800), Region::Via);
        assert_eq!(memory.region(0xB401), Region::AtoMmc);
        assert_eq!(memory.region(0xC000), Region::Rom(RomSlot::Basic));
        assert_eq!(memory.region(0xFFFC), Region::Rom(RomSlot::Kernel));
    }

    #[test]
    fn ram_powers_up_zero_except_the_rnd_seed() {
        let memory = Memory::new(RamPreset::With22KExpansion);
        // BASIC's RND seed (08-0B) must not be zero, or RND gives nothing.
        assert!(memory.ram[RND_SEED].iter().any(|&b| b != 0));
        // Everything else is zero, which the ROMs assume (see power_on_ram).
        let others_nonzero = memory
            .ram
            .iter()
            .enumerate()
            .filter(|(address, byte)| **byte != 0 && !RND_SEED.contains(address))
            .count();
        assert_eq!(others_nonzero, 0);
        assert_eq!(
            memory.ram[0xFD], 0,
            "the AtoMMC ROM's current bank starts at 0"
        );
    }

    /// Which of these addresses have RAM, for each configuration.
    fn ram_at(preset: RamPreset, addrs: &[u16]) -> Vec<bool> {
        let memory = Memory::new(preset);
        addrs
            .iter()
            .map(|&a| memory.region(a) == Region::Ram)
            .collect()
    }

    #[test]
    fn each_preset_fits_the_ram_atomulator_describes() {
        //                                  0000   03FF   0400   09FF   0B00   1FFF   2000   27FF   2800   3BFF   3C00   3FFF   4000   7FFF
        let probe = [
            0x0000, 0x03FF, 0x0400, 0x09FF, 0x0B00, 0x1FFF, 0x2000, 0x27FF, 0x2800, 0x3BFF, 0x3C00,
            0x3FFF, 0x4000, 0x7FFF,
        ];
        let (t, f) = (true, false);
        assert_eq!(
            ram_at(RamPreset::Minimal, &probe),
            [t, t, f, f, f, f, f, f, f, f, f, f, f, f],
            "1K only"
        );
        assert_eq!(
            ram_at(RamPreset::MotherboardOnly, &probe),
            [t, t, f, f, f, f, f, f, t, t, f, f, f, f],
            "plus 5K at 2800"
        );
        assert_eq!(
            ram_at(RamPreset::WithDiskRam, &probe),
            [t, t, f, f, f, f, t, t, t, t, t, t, f, f],
            "plus the disk system's 3K: 2000-3FFF"
        );
        assert_eq!(
            ram_at(RamPreset::With16KExpansion, &probe),
            [t, t, f, f, f, f, t, t, t, t, t, t, t, t],
            "plus 16K at 4000"
        );
        assert_eq!(
            ram_at(RamPreset::With22KExpansion, &probe),
            [t, t, t, t, t, t, t, t, t, t, t, t, t, t],
            "plus the low pages"
        );
    }

    #[test]
    fn the_disk_controller_shows_at_0a00_unless_the_23k_expansion_covers_it() {
        // The 23K expansion has RAM there, so the controller (if fitted) is
        // hidden: that is the machine for the AtoMMC, which has no floppies.
        // Every other configuration leaves the page to the controller.
        for preset in RamPreset::ALL {
            let mut memory = Memory::new(preset);
            memory.set_disk_interface_fitted(true);
            let expected = if preset == RamPreset::With23KExpansion {
                Region::Ram
            } else {
                Region::Fdc
            };
            assert_eq!(memory.region(0x0A00), expected, "{preset:?}");
        }
    }

    #[test]
    fn video_ram_beyond_the_fitted_amount_does_not_answer() {
        let mut memory = Memory::new(RamPreset::default());
        assert_eq!(memory.video_ram_kb(), 8, "all of it by default");
        assert_eq!(memory.region(0x9FFF), Region::VideoRam);

        memory.set_video_ram_kb(2);
        assert_eq!(memory.region(0x8000), Region::VideoRam);
        assert_eq!(memory.region(0x87FF), Region::VideoRam);
        assert_eq!(memory.region(0x8800), Region::Unmapped);
        assert_eq!(memory.region(0x9FFF), Region::Unmapped);

        memory.set_video_ram_kb(0);
        assert_eq!(memory.video_ram_kb(), 1, "at least 1K");
        memory.set_video_ram_kb(99);
        assert_eq!(memory.video_ram_kb(), 8, "at most 8K");
    }

    #[test]
    fn the_default_is_the_22k_expansion_and_every_preset_has_its_own_name() {
        assert_eq!(RamPreset::default(), RamPreset::With22KExpansion);
        let names: std::collections::HashSet<_> =
            RamPreset::ALL.iter().map(|p| p.label()).collect();
        assert_eq!(names.len(), RamPreset::ALL.len());
    }

    #[test]
    fn expanded_layout_has_ram_in_the_low_pages_around_the_disk_controller() {
        // Software such as Chuckie Egg keeps its variables here.
        let mut memory = Memory::new(RamPreset::With22KExpansion);
        memory.set_disk_interface_fitted(true);
        for addr in [0x0400, 0x07FF, 0x09FF, 0x0B00, 0x1FFF, 0x2000, 0x7FFF] {
            assert_eq!(memory.region(addr), Region::Ram, "{addr:04X}");
        }
        assert_eq!(memory.region(0x0A00), Region::Fdc);
        assert_eq!(
            Memory::new(RamPreset::With16KExpansion).region(0x0400),
            Region::Unmapped
        );
    }

    #[test]
    fn disk_controller_appears_only_when_fitted() {
        let mut memory = Memory::new(RamPreset::With16KExpansion);
        assert_eq!(memory.region(0x0A04), Region::Unmapped);
        memory.set_disk_interface_fitted(true);
        assert_eq!(memory.region(0x0A04), Region::Fdc);
    }

    #[test]
    fn empty_rom_socket_reads_open_bus() {
        let memory = Memory::new(RamPreset::With16KExpansion);
        assert_eq!(memory.read_rom(RomSlot::Basic, 0xC123), 0xC1);
    }

    // ---- Where the SID card answers ----------------------------------------------------

    #[test]
    fn the_sid_is_at_bdc0_unless_moved() {
        let memory = Memory::new(RamPreset::With22KExpansion);
        assert_eq!(memory.sid_address, SidAddress::Bdc0);
        assert_eq!(memory.region(0xBDC0), Region::Sid);
        assert_eq!(memory.region(0xBDDF), Region::Sid);
        assert_ne!(memory.region(0xBDBF), Region::Sid);
        assert_ne!(memory.region(0xBDE0), Region::Sid);
        assert_eq!(
            memory.region(0x9FC0),
            Region::VideoRam,
            "8K of video RAM is fitted"
        );
    }

    #[test]
    fn at_9fc0_the_sid_shadows_the_top_of_the_video_ram_and_leaves_bdc0_empty() {
        let mut memory = Memory::new(RamPreset::With22KExpansion);
        memory.set_sid_address(SidAddress::NineFc0);
        assert_eq!(memory.region(0x9FC0), Region::Sid);
        assert_eq!(memory.region(0x9FDF), Region::Sid);
        assert_eq!(memory.region(0x9FBF), Region::VideoRam, "just below it");
        assert_eq!(memory.region(0x9FE0), Region::VideoRam, "just above it");
        assert_eq!(
            memory.region(0xBDC0),
            Region::Unmapped,
            "nothing answers at the old place"
        );
    }

    #[test]
    fn a_card_that_is_not_fitted_answers_at_neither_address() {
        let mut memory = Memory::new(RamPreset::With22KExpansion);
        memory.set_sid_fitted(false);
        for address in SidAddress::ALL {
            memory.set_sid_address(address);
            assert_ne!(memory.region(address.first()), Region::Sid);
        }
    }

    #[test]
    fn the_two_addresses_are_32_registers_each_and_named() {
        assert_eq!(SidAddress::Bdc0.first(), 0xBDC0);
        assert_eq!(SidAddress::NineFc0.first(), 0x9FC0);
        for address in SidAddress::ALL {
            assert!(address.contains(address.first()));
            assert!(address.contains(address.first() + 31));
            assert!(!address.contains(address.first() + 32));
            assert!(!address.contains(address.first() - 1));
            assert!(
                address
                    .label()
                    .starts_with(&format!("{:X}", address.first()))
            );
        }
    }

    #[test]
    fn the_sid_decoding_does_not_disturb_the_other_devices_around_it() {
        for address in SidAddress::ALL {
            let mut memory = Memory::new(RamPreset::With22KExpansion);
            memory.set_sid_address(address);
            assert_eq!(memory.region(0xB000), Region::Ppi);
            assert_eq!(memory.region(0xB800), Region::Via);
            assert_eq!(memory.region(0xC000), Region::Rom(RomSlot::Basic));
            assert_eq!(memory.region(0x8000), Region::VideoRam);
            assert_eq!(memory.region(0x2900), Region::Ram);
        }
    }

    // ---- The tables must agree with the full decoding ----------------------------
    //
    // `region` and `read_rom` answer from tables built when the configuration
    // changes; `region_exact` and `read_rom_exact` are the original, slow
    // decoding. These tests put the machine in a great many configurations and
    // check that the fast answer is the slow one, so that a setter that forgets
    // to rebuild the tables, or a page wrongly treated as one device, is caught.

    /// ROMs, a board image and a GDOS image whose every 4K block differs, so
    /// that reading the wrong one shows.
    fn memory_with_distinct_roms(preset: RamPreset) -> Memory {
        let mut memory = Memory::new(preset);
        for slot in RomSlot::ALL {
            let rom: Vec<u8> = (0..ROM_SIZE)
                .map(|i| {
                    (i as u8)
                        .wrapping_mul(7)
                        .wrapping_add(slot.index() as u8 + 1)
                })
                .collect();
            memory.load_rom(slot, &rom).unwrap();
        }
        memory
    }

    fn board_image() -> Vec<u8> {
        (0..super::super::ramrom::IMAGE_SIZE)
            .map(|i| ((i / ROM_SIZE) as u8) ^ (i as u8))
            .collect()
    }

    fn gdos_image() -> Vec<u8> {
        (0..GDOS_IMAGE_SIZE)
            .map(|i| ((i / ROM_SIZE) as u8).wrapping_add(i as u8 >> 1))
            .collect()
    }

    /// The addresses worth checking in each page: the ends, and where the SID
    /// card, the WD1770 and the board's registers sit.
    const PROBES: [u16; 8] = [0x00, 0x01, 0x10, 0x14, 0x1F, 0xC0, 0xDF, 0xFF];

    fn assert_tables_match(memory: &Memory, what: &str) {
        for page in 0..=255u16 {
            for low in PROBES {
                let addr = page << 8 | low;
                assert_eq!(
                    memory.region(addr),
                    memory.region_exact(addr),
                    "region at {addr:04X}: {what}"
                );
            }
        }
        for slot in RomSlot::ALL {
            let start: u16 = match slot {
                RomSlot::Utility => 0xA000,
                RomSlot::Basic => 0xC000,
                RomSlot::FloatingPoint => 0xD000,
                RomSlot::Disk => 0xE000,
                RomSlot::Kernel => 0xF000,
            };
            for offset in [0, 1, 0x7FF, 0x800, 0xFFE, 0xFFF] {
                let addr = start + offset;
                // The live RAM the board can show in the utility socket is
                // read directly, not from the table.
                let exact = if memory.utility_is_ram && slot == RomSlot::Utility {
                    memory.ram[utility_ram_address(addr)]
                } else {
                    memory.read_rom_exact(slot, addr)
                };
                assert_eq!(
                    memory.read_rom(slot, addr),
                    exact,
                    "{slot:?} ROM at {addr:04X}: {what}"
                );
            }
        }
    }

    #[test]
    fn the_tables_match_the_full_decoding_for_every_address() {
        // Exhaustively, for the machines people use.
        let image = board_image();
        for with_board in [false, true] {
            for with_gdos in [false, true] {
                let mut memory = memory_with_distinct_roms(RamPreset::With22KExpansion);
                memory.set_disk_interface_fitted(true);
                if with_board {
                    memory.set_board(Some(RamRomBoard::new(&image, 0x04).unwrap()));
                } else if with_gdos {
                    memory.install_gdos(&gdos_image()).unwrap();
                }
                for addr in 0..=0xFFFFu16 {
                    assert_eq!(memory.region(addr), memory.region_exact(addr), "{addr:04X}");
                }
            }
        }
    }

    #[test]
    fn the_tables_match_the_full_decoding_in_every_configuration() {
        let image = board_image();
        let gdos = gdos_image();
        for preset in RamPreset::ALL {
            for disk_fitted in [false, true] {
                for sid in [None, Some(SidAddress::Bdc0), Some(SidAddress::NineFc0)] {
                    for video_kb in [1, 8] {
                        // No board: with and without GDOS (and one of its banks).
                        for gdos_bank in [None, Some(0), Some(9)] {
                            let mut memory = memory_with_distinct_roms(preset);
                            memory.set_disk_interface_fitted(disk_fitted);
                            memory.set_video_ram_kb(video_kb);
                            memory.set_sid_fitted(sid.is_some());
                            memory.set_sid_address(sid.unwrap_or_default());
                            if let Some(bank) = gdos_bank {
                                memory.install_gdos(&gdos).unwrap();
                                memory.set_gdos_bank(bank);
                            }
                            assert_tables_match(
                                &memory,
                                &format!(
                                    "{preset:?} disk {disk_fitted} sid {sid:?} {video_kb}K gdos {gdos_bank:?}"
                                ),
                            );
                        }
                        // With the board: every flag setting, two jumper settings
                        // and two banks.
                        for jumpers in [0x00, 0x0F] {
                            for flags in 0..16u8 {
                                for bank in [0, 5] {
                                    let mut memory = memory_with_distinct_roms(preset);
                                    memory.set_disk_interface_fitted(disk_fitted);
                                    memory.set_video_ram_kb(video_kb);
                                    memory.set_sid_fitted(sid.is_some());
                                    memory.set_sid_address(sid.unwrap_or_default());
                                    memory.set_board(Some(
                                        RamRomBoard::new(&image, jumpers).unwrap(),
                                    ));
                                    memory.edit_board(|board| board.set_registers(bank, flags));
                                    assert_tables_match(
                                        &memory,
                                        &format!(
                                            "{preset:?} disk {disk_fitted} sid {sid:?} {video_kb}K board jumpers {jumpers:X} flags {flags:X} bank {bank}"
                                        ),
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn changing_the_board_or_gdos_changes_what_a_rom_read_returns() {
        // The tables are rebuilt by every way of changing the machine.
        let image = board_image();
        let mut memory = memory_with_distinct_roms(RamPreset::With22KExpansion);
        let plain_basic = memory.read_rom(RomSlot::Basic, 0xC123);
        memory.set_board(Some(RamRomBoard::new(&image, 0x04).unwrap()));
        let board_basic = memory.read_rom(RomSlot::Basic, 0xC123);
        assert_ne!(plain_basic, board_basic, "the board supplies BASIC now");
        assert_eq!(board_basic, memory.read_rom_exact(RomSlot::Basic, 0xC123));

        // A bank written through the register is seen at once.
        let bank_0 = memory.read_rom(RomSlot::Utility, 0xA010);
        memory.write_board_register(0xBFFF, 0x07);
        let bank_7 = memory.read_rom(RomSlot::Utility, 0xA010);
        assert_ne!(bank_0, bank_7);
        assert_eq!(bank_7, memory.read_rom_exact(RomSlot::Utility, 0xA010));

        // Taking the board out brings the fitted ROM back.
        memory.set_board(None);
        assert_eq!(memory.read_rom(RomSlot::Basic, 0xC123), plain_basic);

        // GDOS shows its bank in the disk ROM socket.
        memory.install_gdos(&gdos_image()).unwrap();
        memory.set_gdos_bank(3);
        assert_eq!(
            memory.read_rom(RomSlot::Disk, 0xE005),
            gdos_image()[3 * ROM_SIZE + 5]
        );
        memory.set_gdos_bank(4);
        assert_eq!(
            memory.read_rom(RomSlot::Disk, 0xE005),
            gdos_image()[4 * ROM_SIZE + 5]
        );
    }

    #[test]
    fn the_sid_card_and_gdos_registers_are_found_inside_their_pages() {
        // These two split a page, so the table cannot decide them alone.
        let mut memory = memory_with_distinct_roms(RamPreset::With22KExpansion);
        memory.set_sid_address(SidAddress::NineFc0);
        assert_eq!(memory.region(0x9FC0), Region::Sid);
        assert_eq!(memory.region(0x9FBF), Region::VideoRam);
        memory.set_sid_address(SidAddress::Bdc0);
        assert_eq!(memory.region(0x9FC0), Region::VideoRam, "it has moved");
        assert_eq!(memory.region(0xBDC0), Region::Sid);
        assert_eq!(memory.region(0xBDBF), Region::Unmapped);
        memory.install_gdos(&gdos_image()).unwrap();
        assert_eq!(memory.region(0xBC10), Region::Gdos1770);
        assert_eq!(memory.region(0xBC14), Region::Gdos1770);
        assert_eq!(memory.region(0xBC15), Region::Unmapped);
    }
}
