-- Fixture (abbreviated, shaped after Module:Enemies/data/grineer; DS:wiki §6).
return {
	["Heavy Gunner"] = {
		General = {
			Description = "High damage minigun", Faction = "Grineer", Image = "HeavyGunnerDE.png",
			InternalName = "/Lotus/Types/Enemies/Grineer/AIWeek/MinigunBombard",
			Link = "Heavy Gunner", Name = "Heavy Gunner", Scans = 3, Type = "Heavy Ranged",
			Weapons = { "Gorgon", "Sheev" },
			--Introduced = "?",
		},
		Stats = {
			Attacks = { { AttackName = "Shot Damage", DamageDistribution = { Impact = 0.75, Puncture = 0.15, Slash = 0.1 },
			              TotalDamage = 8, StatusChance = 0.05 } },
			Health = 300, EximusHealth = 300, EximusSHield = 150, Armor = 500, Affinity = 500, BaseLevel = 8,
			Multis = { "Head: 3.0x" },
		},
	},
	["Grineer Queens"] = { General = { Faction = "Grineer", Name = "Grineer Queens", Image = "Q.png", Weapons = {} }, Stats = {} },
}
