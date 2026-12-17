// Texty kalkulačky dat.
import { localized, pluralCs } from "$lib/i18n";

export const tx = localized({
  cs: {
    menu: "Kalkulačka dat",
    menuTitle: "Rozdíl mezi daty, datum plus nebo minus doba, den v týdnu",
    title: "Kalkulačka dat",
    /** Popis zadaného data: den v týdnu je z jádra, znamení také. */
    dayOfYear: (n: number) => `${n}. den roku`,
    leapYear: ", přestupný rok",
    zodiac: (sign: string) => `znamení ${sign}`,
    differenceTitle: "Rozdíl mezi daty a den v týdnu",
    from: "Od",
    to: "Do",
    /** Vzor zápisu data v poli (den, měsíc, rok). */
    datePlaceholder: "d. m. rrrr",
    today: "dnes",
    earlier: " (druhé datum je dřívější)",
    days: (n: number) => pluralCs(Math.abs(n), "den", "dny", "dní"),
    weeks: (n: number) => pluralCs(Math.abs(n), "týden", "týdny", "týdnů"),
    /** „celkem 400 dní = 57 týdnů a 1 den“ */
    total: (days: string, weeks: string, rest: string | null) => `celkem ${days} = ${weeks}${rest ? ` a ${rest}` : ""}`,
    useBelow: "použít níže",
    addTitle: "Datum plus nebo minus doba",
    sign: "Plus nebo minus",
    years: "Roky",
    months: "Měsíce",
    daysLabel: "Dny",
    /** Za čísly: „5 let 2 měsíců 3 dní“ (počet je v poli před slovem). */
    yearsUnit: "let",
    monthsUnit: "měsíců",
    daysUnit: "dní",
    gregorian:
      "Počítá se v gregoriánském kalendáři. V Čechách platí od ledna 1584; starší záznamy v matrikách bývají v juliánském kalendáři (o 10 dní jinde).",
  },
});
