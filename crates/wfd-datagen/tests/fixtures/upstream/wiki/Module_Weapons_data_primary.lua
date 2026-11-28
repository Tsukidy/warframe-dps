-- Fixture (abbreviated, shaped after Module:Weapons/data/primary; DS:wiki §3).
return {
	Acceltra = {
		AmmoMax = 96, AmmoType = "Primary",
		Attacks = {
			{ AmmoCost = 1, AttackIndex = 1, AttackName = "Rocket Impact", CritChance = 0.32, CritMultiplier = 2.8,
			  Damage = { Impact = 35 }, FireRate = 12, ForcedProcs = { "Impact" }, IsSilent = false,
			  MaxSpread = 7, MinSpread = 1.5, Multishot = 1, PunchThrough = 0, ShotSpeed = 70,
			  ShotType = "Projectile", StatusChance = 0.06 },
			{ AttackIndex = 2, AttackName = "Rocket Explosion", AttackParentIndex = 1, CritChance = 0.32,
			  CritMultiplier = 2.8, Damage = { Puncture = 35.2, Slash = 8.8 },
			  Falloff = { EndRange = 4, Reduction = 0.5, StartRange = 0 }, FireRate = 12, IsSilent = false,
			  Multishot = 1, PunchThrough = 0, Range = 4, ShotType = "AoE", StatusChance = 0.06 },
		},
		Class = "Rifle", CompatibilityTags = { "PROJECTILE", "AOE", "ASSAULT_AMMO" },
		Disposition = 1.2, _RetiredDisposition = 0.65, ExilusPolarity = "Madurai", Family = "Acceltra",
		InternalName = "/Lotus/Weapons/Tenno/LongGuns/SapientPrimary/SapientPrimaryWeapon",
		Introduced = "25.7", Magazine = 48, Mastery = 8, MaxRank = 30, Name = "Acceltra",
		Polarities = { "Naramon" }, Reload = 2, Slot = "Primary", Traits = { "Tenno" }, Trigger = "Auto",
		_TooltipAttackDisplay = 2,
	},
	Lanka = {
		Attacks = {
			{ AttackName = "Charged Shot", ChargeTime = 1, CritChance = 0.25, CritMultiplier = 2,
			  Damage = { Electricity = 525 }, FireRate = math.huge, PunchThrough = math.huge,
			  ShotType = "Hit-Scan", StatusChance = 0.25 },
		},
		Class = "Sniper Rifle", InternalName = "/Lotus/Weapons/Corpus/LongGuns/CorpusRailgun/CorpusRailgun",
		Name = "Lanka", Polarities = {}, Slot = "Primary", Trigger = "Charge", Users = {},
	},
	["Mk I Railgun"] = { _IgnoreEntry = true, Name = "Mk I Railgun", Attacks = {}, Slot = "Primary" },
}
