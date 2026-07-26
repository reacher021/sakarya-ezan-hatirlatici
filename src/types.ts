export type PrayerToggle = {
  imsak: boolean;
  gunes: boolean;
  ogle: boolean;
  ikindi: boolean;
  aksam: boolean;
  yatsi: boolean;
};

export type Settings = {
  city: string;
  district: string;
  notifications_enabled: boolean;
  lead_minutes: number;
  prayer_notifications: PrayerToggle;
  start_with_windows: boolean;
  volume_auto_enabled: boolean;
  volume_target_percent: number;
  volume_restore_minutes: number;
  sent_notification_keys: string[];
};

export type TodayPrayerRow = {
  name: string;
  time: string;
  enabled: boolean;
};

export type TodayView = {
  date_label: string;
  times: TodayPrayerRow[];
  last_update_label: string;
  next_prayer_label: string | null;
  status_message: string | null;
};

export type AppSnapshot = {
  settings: Settings;
  today: TodayView | null;
  data_dir: string;
  has_cache: boolean;
};

export type CommandResult = {
  ok: boolean;
  message: string;
};
