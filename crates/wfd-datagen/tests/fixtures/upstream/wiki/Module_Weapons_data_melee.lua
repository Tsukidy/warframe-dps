-- Fixture (abbreviated, shaped after Module:Weapons/data/melee).
return {
	["Nikana Prime"] = {
		Attacks = {
			{ AttackName = "Normal Attack", CritChance = 0.28, CritMultiplier = 2.4,
			  Damage = { Impact = 9.9, Puncture = 9.9, Slash = 178.2 }, FireRate = 1.083, StatusChance = 0.28 },
			{ AttackName = "Slam Attack", CritChance = 0.28, CritMultiplier = 2.4, Damage = { Impact = 594 },
			  FireRate = 1.083, ShotType = "AoE", StatusChance = 0.28 },
		},
		BlockAngle = 55, Class = "Nikana", ComboDur = 5, FollowThrough = 0.7, HeavyAttack = 990,
		InternalName = "/Lotus/Weapons/Tenno/Melee/Swords/PrimeKatana/PrimeNikana", MeleeRange = 2.5,
		Name = "Nikana Prime", Polarities = {}, Slot = "Melee", SlideAttack = 396, StancePolarity = "Madurai",
		SweepRadius = 0.5, Traits = { "Prime" }, WindUp = 0.5,
	},
}
