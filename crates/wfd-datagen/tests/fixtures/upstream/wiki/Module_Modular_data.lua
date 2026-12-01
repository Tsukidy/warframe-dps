-- Fixture (abbreviated, shaped after Module:Modular/data; DS:wiki §3 "Kitgun / Zaw").
return {
	KitgunSecondary = {
		Chamber = { Catchmoon = { CritChance = 0.21, CritMultiplier = 2, StatusChance = 0.21, ForcedProcs = { "Impact" },
		                          Damage = { Base = { Heat = 167, Impact = 89 }, Gibber = { Heat = 119, Impact = 41 } },
		                          FireRate = { Gibber = 3.17 }, Falloff = { StartRange = 8, EndRange = 16, Reduction = 0.9375 },
		                          Magazine = { Low = 7, Med = 9 }, Name = "Catchmoon", Range = 20, Accuracy = 5.9 } },
		Grip = { Gibber = { Name = "Gibber", Recoil = -0.5 } },
		Loader = { Arcroid = { CritChance = 0.03, CritMultiplier = 0, Magazine = "Med", Name = "Arcroid", Reload = 1.5,
		                       StatusChance = 0.03 } },
	},
	KitgunPrimary = { Chamber = {}, Grip = {}, Loader = {} },
	Zaw = {
		Strike = { ["Plague Keewar"] = { CritChance = 0.18, CritMultiplier = 2, StatusChance = 0.22,
		                                 Damage = { Impact = 88, Puncture = 57, Slash = 91, Viral = 70 }, Speed = -0.033,
		                                 Disposition = 0.75, Type = { OneHanded = "Scythe", TwoHanded = "Staff" },
		                                 Multi = { OneHanded = { Base = 1, Slide = 2 }, TwoHanded = { Base = 0.85 } },
		                                 Name = "Plague Keewar" } },
		Grip = { Peye = { Damage = -4, Name = "Peye", Speed = 1, Type = "OneHanded" } },
		Link = { ["Ekwana Jai"] = { CritChance = -0.04, Damage = -4, Name = "Ekwana Jai", Speed = 0.083, StatusChance = 0.07 } },
	},
	MOA = { Core = { Alcrom = { Armor = 0.05, Health = 0.05, Name = "Alcrom", Shield = 0.05 } } },
	Hound = { Core = { Adlet = { Armor = 0, Health = 0, Name = "Adlet", Shield = 0 } } },
}
