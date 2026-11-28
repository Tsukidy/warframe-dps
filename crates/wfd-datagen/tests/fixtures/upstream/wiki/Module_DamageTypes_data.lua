-- Fixture (abbreviated, shaped after Module:DamageTypes/data; DS:wiki §7). Like the real module it runs code at load.
local DamageTypes = {
	Health = {
		Grineer = { Faction = { "Grineer" }, Introduced = "36", InternalName = "RK_GRINEER_FACTION", Name = "Grineer",
		            Positives = { { "Corrosive", 50 }, { "Impact", 50 } }, Type = "Health", Color = "#666B60" },
		Shield = { Faction = "Tenno", Introduced = "11", Name = "Shield", Type = "Shield",
		           Positives = { { "Magnetic", 75 }, { "Cold", 50 } }, Negatives = {}, Bypass = { "Toxin", { "True", 50 } } },
	},
	Types = {
		Slash = { InternalName = "DT_SLASH", Name = "Slash", ProcInternalName = "PT_BLEEDING", Status = { "Bleed DoT" },
		          Positives = { "Infested", "Narmer" }, Negatives = { "Tenno Shield" } },
		Corrosive = { InternalName = "DT_CORROSIVE", Name = "Corrosive", Types = { "Electricity", "Toxin" } },
	},
	Procs = { Bleed = { Name = "Bleed" } },
}
DamageTypes.total = {}
for k, t in pairs(DamageTypes.Types) do
	for _, v in ipairs(t.Positives or {}) do
		DamageTypes.total[k .. "/" .. v] = 1
	end
end
return DamageTypes
