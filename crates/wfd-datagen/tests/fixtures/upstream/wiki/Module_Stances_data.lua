-- Fixture (abbreviated, shaped after Module:Stances/data; DS:wiki §8): the shared combos come from the weapon
-- type's table through addSharedCombos, as in the real module.
local SHARED_COMBOS = { "Heavy", "Slide", "Aerial", "Wall", "Finisher", "Slam" }

local function addSharedCombos(StanceData)
	for name, stance in pairs(StanceData) do
		if (name ~= '__Legend') then
			for _, comboname in ipairs(SHARED_COMBOS) do
				if not stance[comboname] then
					local weaponstance = StanceData[stance['WeaponType']]
					if not weaponstance then
						error('addSharedCombos(StanceData): Missing shared combo table for weapon type "'..stance['WeaponType']..'"')
					end
					weaponstance[comboname].FromWeapon = true
					stance[comboname] = weaponstance[comboname]
				end
			end
		end
	end
	return StanceData
end

local one = { Attacks = { { Dmg = { 100 }, Hits = { 1 } } } }
local StanceData = {
	["Argent Scourge"] = {
		Neutral = { Name = "Roaring Whirlwind", Attacks = { { Dmg = { 100, 100 }, Hits = { 1, 1 } } } },
		Forward = { Name = "Cutting Tempest", Duration = 1.5,
		            Attacks = { { Dmg = { 200, 400, 100 }, Hits = { 1, 1, 1 }, Procs = { [1] = "", [3] = "" },
		                          Types = { "Sweep", "", "Slam" } } } },
		ConclaveOnly = true, StanceName = "Argent Scourge", WeaponType = "Polearm",
	},
	Polearm = {
		Heavy = { Name = "The Way", Attacks = { { Dmg = { 100, 100, 100 }, Hits = { 3, 2, 1 },
		                                          Procs = { "", "Bleed", { "Bleed", "Knockdown" } }, Shape = "Heavy" } } },
		Slide = one, Aerial = one, Wall = one, Finisher = one,
		Slam = { Name = "Slam Attack", Attacks = { { Dmg = { 200 }, Hits = { 1 }, Types = { "Slam" } } } },
		StanceName = "Polearm", StancelessStance = true, WeaponType = "Polearm",
	},
	__Legend = { Damage = "Damage", Hits = "Hits", StanceName = "Legend" },
}

return addSharedCombos(StanceData)
