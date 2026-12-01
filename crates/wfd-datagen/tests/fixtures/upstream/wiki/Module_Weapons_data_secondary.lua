-- Fixture (abbreviated, shaped after Module:Weapons/data/secondary).
return {
	Furis = {
		Attacks = {
			{ AttackName = "Normal Attack", CritChance = 0.05, CritMultiplier = 2,
			  Damage = { Impact = 3, Puncture = 14, Slash = 3 }, FireRate = 10, ShotType = "Hit-Scan",
			  StatusChance = 0.12, Multishot = 1 },
			{ AttackName = "Incarnon Form", CritChance = 0.26, CritMultiplier = 3.4, Damage = { Heat = 100 },
			  Falloff = { StartRange = 10, EndRange = 16, Reduction = 0.48 }, FireRate = 12,
			  IncarnonCharges = 280, ShotType = "Hit-Scan", StatusChance = 0.24 },
		},
		Class = "Pistol", IncarnonImage = "FurisIncarnon.png", InternalName = "/Lotus/Weapons/Tenno/Pistol/AutoPistol",
		Magazine = 35, Name = "Furis", Reload = 1.4, Slot = "Secondary", Trigger = "Auto",
		NewUpstreamField = 1,
	},
}
