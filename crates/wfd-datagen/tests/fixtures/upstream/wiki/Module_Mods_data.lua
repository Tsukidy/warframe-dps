-- Fixture (abbreviated, shaped after Module:Mods/data; DS:wiki §4).
local modData = {
	Mods = {
		Serration = {
			BaseDrain = 4, CodexSecret = false, Description = "+165% Damage",
			Incompatible = { "Amalgam Serration", "Higasa Serration", "Flawed Serration", "Spectral Serration" },
			InternalName = "/Lotus/Upgrades/Mods/Rifle/WeaponDamageAmountMod", MaxRank = 10, Name = "Serration",
			Polarity = "Madurai", Rarity = "Uncommon", Tradable = true, Transmutable = true, Type = "Rifle",
			UpgradeTypes = { "WEAPON_DAMAGE_AMOUNT" },
		},
		["Galvanized Chamber"] = {
			BaseDrain = 6, Class = "Galvanized", Description = "+80% Multishot\r\nOn Kill:\r\n+30% Multishot for 20s. Stacks up to 5x.",
			MaxRank = 10, Name = "Galvanized Chamber", Polarity = "Madurai", Rarity = "Rare", Type = "Rifle",
			UpgradeTypes = {}, Incompatible = {},
		},
		Cannonade = { _IgnoreEntry = true, Name = "Cannonade", Type = "Pistol", MaxRank = 5 },
	},
	Sets = {
		["Vigilante Set"] = { _IgnoreEntry = true, Description = "Primary Weapons: +5% Chance to Enhance Critical Hits per piece",
		                      InternalName = "/Lotus/Upgrades/Mods/Sets/Vigilante/VigilanteSetMod", Link = "Vigilante Set",
		                      Name = "Vigilante Set", NumUpgradesInSet = 6, Type = "Primary" },
	},
	DefaultUpgrades = {
		["/Lotus/Weapons/Grineer/KuvaLich/Upgrades/InnateDamageRandomMod"] = {
			_IgnoreEntry = true, InternalName = "/Lotus/Weapons/Grineer/KuvaLich/Upgrades/InnateDamageRandomMod",
			IsDefaultUpgrade = true, Link = "Kuva Lich", Name = "Innate damage", Type = "Primary",
		},
	},
}
return modData
