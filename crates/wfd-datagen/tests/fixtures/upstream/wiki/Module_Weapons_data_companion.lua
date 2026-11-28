-- Fixture (abbreviated, shaped after Module:Weapons/data/companion).
return {
	["Burst Laser"] = {
		Attacks = { { AttackName = "Normal Attack", CritChance = 0.04, CritMultiplier = 1.5, Damage = { Electricity = 11 },
		              FireRate = 2.3, ForcedProc = { "Electricity" }, IsSlilent = true, ShotType = "Hit-Scan",
		              StatusChance = 0.1 } },
		AmmoMax = math.huge, Class = "Companion Weapon", Name = "Burst Laser", Slot = "Robotic",
	},
}
