/// Values for [`Cartridge`](crate::Cartridge).`cartridge_hardware_type`.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Ord, PartialOrd)]
#[repr(transparent)]
pub struct CartridgeType(pub u16);

#[allow(non_upper_case_globals)]
#[allow(missing_docs)]
impl CartridgeType {
    // This list ist partly based on https://sourceforge.net/p/vice-emu/code/HEAD/tree/trunk/vice/src/cartridge.h
    pub const Generic: Self = Self(0);
    pub const ActionReplayV5: Self = Self(1);
    pub const KcsPowerCartridge: Self = Self(2);
    pub const FinalCartridge3: Self = Self(3);
    pub const SimonsBasic: Self = Self(4);
    pub const Ocean: Self = Self(5);
    pub const ExpertCartridge: Self = Self(6);
    pub const FunplayPowerplay: Self = Self(7);
    pub const SuperGames: Self = Self(8);
    pub const AtomicPower: Self = Self(9);
    pub const EpyxFastLoad: Self = Self(10);
    pub const Westermann: Self = Self(11);
    pub const RexUtility: Self = Self(12);
    pub const FinalCartridge1: Self = Self(13);
    pub const MagicFormel: Self = Self(14);
    pub const C64GsSystem3: Self = Self(15);
    pub const WarpSpeed: Self = Self(16);
    pub const Dinamic: Self = Self(17);
    pub const Zaxxon: Self = Self(18);
    pub const MagicDesk: Self = Self(19);
    pub const SuperSnapshotV5: Self = Self(20);
    pub const Comal80: Self = Self(21);
    pub const StructuredBasic: Self = Self(22);
    pub const ROSS: Self = Self(23);
    pub const DelaEP64: Self = Self(24);
    pub const DelaEP7x8: Self = Self(25);
    pub const DelaEP256: Self = Self(26);
    pub const RexEP256: Self = Self(27);
    pub const MikroAssembler: Self = Self(28);
    pub const FinalCartridgePlus: Self = Self(29);
    pub const ActionReplayV4: Self = Self(30);
    pub const StarDOS: Self = Self(31);
    pub const EasyFlash: Self = Self(32);
    pub const EasyFlashXBank: Self = Self(33);
    pub const Capture: Self = Self(34);
    pub const ActionReplayV3: Self = Self(35);
    pub const RetroReplay: Self = Self(36);
    pub const MMC64: Self = Self(37);
    pub const MMCReplay: Self = Self(38);
    pub const IDE64: Self = Self(39);
    pub const SuperSnapshotV4: Self = Self(40);
    pub const IEEE488: Self = Self(41);
    pub const GameKiller: Self = Self(42);
    pub const Prophet64: Self = Self(43);
    pub const Exos: Self = Self(44);
    pub const FreezeFrame: Self = Self(45);
    pub const FreezeMachine: Self = Self(46);
    pub const Snapshot64: Self = Self(47);
    pub const SuperExplodeV5: Self = Self(48);
    pub const MagicVoice: Self = Self(49);
    pub const ActionReplayV2: Self = Self(50);
    pub const Mach5: Self = Self(51);
    pub const DiashowMaker: Self = Self(52);
    pub const Pagefox: Self = Self(53);
    pub const Kingsoft: Self = Self(54);
    pub const SilverRock128: Self = Self(55);
    pub const Formel64: Self = Self(56);
    pub const RGCD: Self = Self(57);
    pub const RRNetMK3: Self = Self(58);
    pub const EasyCalcResult: Self = Self(59);
    pub const GMod2: Self = Self(60);
    pub const MaxBasic: Self = Self(61);
    pub const GMod3: Self = Self(62);
    pub const ZippCode48: Self = Self(63);
    pub const BlackboxV8: Self = Self(64);
    pub const BlackboxV3: Self = Self(65);
    pub const BlackboxV4: Self = Self(66);
    pub const RexRamFloppy: Self = Self(67);
    pub const BisPlus: Self = Self(68);
    pub const SdBox: Self = Self(69);
    pub const MultiMax: Self = Self(70);
    pub const BlackboxV9: Self = Self(71);
    pub const LtKernal: Self = Self(72);
    pub const RamLink: Self = Self(73);
    pub const Drean: Self = Self(74);
    pub const IeeeFlash64: Self = Self(75);
    pub const TurtleGraphics2: Self = Self(76);
    pub const FreezeFrame2: Self = Self(77);
    pub const Partner64: Self = Self(78);
    pub const HyperBasic: Self = Self(79);
    pub const UniversalCartridge1: Self = Self(80);
    pub const UniversalCartridge15: Self = Self(81);
    pub const UniversalCartridge2: Self = Self(82);
    pub const BmpDataTurbo2000: Self = Self(83);
    pub const ProfiDos: Self = Self(84);
    pub const MagicDesk16: Self = Self(85);
}
