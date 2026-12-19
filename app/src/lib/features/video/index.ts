// Pro sociální sítě (video a obrázky): tlačítko Sdílet na kartě osoby a položka v nabídce Export.
import type { Feature } from "../types";
import VideoDialog from "./VideoDialog.svelte";
import { tx } from "./texts";

export const feature: Feature = {
  id: "video",
  get label() {
    return tx().menu;
  },
  get title() {
    return tx().menuTitle;
  },
  menu: "person",
  order: 57,
  component: VideoDialog,
};

export const moreFeatures: Feature[] = [
  {
    id: "video-export",
    get label() {
      return tx().exportMenu;
    },
    get title() {
      return tx().menuTitle;
    },
    menu: "export",
    order: 35,
    component: VideoDialog,
  },
];
