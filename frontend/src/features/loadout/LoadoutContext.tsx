// Pane-level state of the loadout: which slot's picker or riven editor is open. Slots open them through
// `useLoadoutActions()` so the sheet and dialog live once per pane.
import { createContext, useContext } from "react";
import type { SlotId } from "../../state/store";

export interface LoadoutActions {
  openPicker: (slot: SlotId) => void;
  openRiven: (slot: SlotId) => void;
}

export const LoadoutActionsContext = createContext<LoadoutActions>({
  openPicker: () => undefined,
  openRiven: () => undefined,
});

export function useLoadoutActions(): LoadoutActions {
  return useContext(LoadoutActionsContext);
}
