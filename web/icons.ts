// Drift icon set. One grid, one stroke: 24×24, 1.6px stroke, round caps and joins,
// stroke-only paths, currentColor. Add new icons here and only here so the
// interface never drifts back to mixed icon styles.
export const paths = {
  minimize: 'M5 12h14',
  maximize: 'M5 5h14v14H5z',
  restore: 'M9 5h10v10M5 9h10v10H5z',
  close: 'M6 6l12 12M18 6 6 18',
  back: 'M15 5l-7 7 7 7',
  forward: 'M9 5l7 7-7 7',
  reload: 'M20 11a8 8 0 1 0-2.34 6.34M20 4v7h-7',
  download: 'M12 4v12m-4-4 4 4 4-4M5 17v3h14v-3',
  plus: 'M12 5v14M5 12h14',
  search: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l4 4',
  star: 'M12 3.5l2.6 5.3 5.9.9-4.3 4.2 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.5 9.7l5.9-.9z',
  sliders:
    'M4 8h9m4 0h3M4 16h3m4 0h9M15 6.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3M7 14.5a1.5 1.5 0 1 0 0 3 1.5 1.5 0 0 0 0-3',
  moon: 'M20 14.5A8.5 8.5 0 0 1 9.5 4a8.5 8.5 0 1 0 10.5 10.5z',
  file: 'M7 3h7l4 4v14H7zM14 3v4h4',
  split: 'M5 5h14v14H5zM12 5v14',
  copy: 'M9 9h10v10H9zM15 5H7a2 2 0 0 0-2 2v8',
  qr: 'M4 4h5v5H4zM15 4h5v5h-5zM4 15h5v5H4zM15 15h2v2h-2M19 15h1v1h-1M15 19h1v1h-1M19 19h1v1h-1',
  arrow: 'M5 12h14M13 6l6 6-6 6',
  globe:
    'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M3 12h18M12 3c2.4 2.5 3.7 5.5 3.7 9s-1.3 6.5-3.7 9c-2.4-2.5-3.7-5.5-3.7-9s1.3-6.5 3.7-9z',
  image: 'M4 5h16v14H4zM4 16l5-5 4 4 3-2 4 4M9.5 9.7a1.2 1.2 0 1 0 0-2.4 1.2 1.2 0 0 0 0 2.4z',
  appearance: 'M4 5h16v14H4zM4 16l5-5 4 4 3-2 4 4',
  grid: 'M5 5h5v5H5zM14 5h5v5h-5zM5 14h5v5H5zM14 14h5v5h-5z',
  info: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M12 11v6M12 7.5v.5',
  profile: 'M12 4a3.5 3.5 0 1 0 0 7 3.5 3.5 0 0 0 0-7M5 20v-1a7 7 0 0 1 14 0v1',
  updates: 'M20 4v6h-6M4 20v-6h6M5 10a7 7 0 0 1 11-5l4 5M4 14l4 5a7 7 0 0 0 11-5',
} as const;

export type IconName = keyof typeof paths;
