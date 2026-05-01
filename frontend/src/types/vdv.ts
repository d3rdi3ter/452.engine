export interface FileHeader {
  table_name: string;
  table_name_de: string;
  table_code?: number;
  charset: string;
  source?: string;
  version?: string;
  columns: string[];
  row_count: number;
}

export interface Stop {
  basis_version: number;
  onr_typ_nr: number;
  ort_nr: number;
  ort_name: string;
  ort_ref_ort?: number;
  ort_ref_ort_typ?: number;
  ort_pos_laenge?: number;
  ort_pos_breite?: number;
}

export interface Line {
  basis_version: number;
  li_nr: number;
  str_li_var: string;
  routen_nr?: number;
  li_ri_nr?: number;
  bereich_nr?: number;
}

export interface Journey {
  basis_version: number;
  frt_fid: number;
  frt_start: number;
  li_nr: number;
  tagesart_nr: number;
  um_uid?: number;
}

export interface Block {
  basis_version: number;
  tagesart_nr: number;
  um_uid: number;
}

export interface RouteSequence {
  basis_version: number;
  li_nr: number;
  str_li_var: string;
  li_lfd_nr: number;
  onr_typ_nr: number;
  ort_nr: number;
}

export interface Link {
  basis_version: number;
  bereich_nr: number;
  onr_typ_nr: number;
  ort_nr: number;
  sel_ziel: number;
  sel_laenge: number;
}

export interface DeadRun {
  basis_version: number;
  ort_nr: number;
  ueb_ziel: number;
  ueb_laenge: number;
}

export interface DayType {
  basis_version: number;
  tagesart_nr: number;
  tagesart_text: string;
}

export interface VdvDataset {
  language: string;
  file_headers: FileHeader[];
  stops: Stop[];
  lines: Line[];
  journeys: Journey[];
  blocks: Block[];
  route_sequences: RouteSequence[];
  links: Link[];
  dead_runs: DeadRun[];
  day_types: DayType[];
  journey_connections: any[];
}

export interface ValidationError {
  entity: string;
  id: string;
  message: string;
  severity: "Error" | "Warning" | "Info";
}

export interface EngineResult<T> {
  success: boolean;
  data?: T;
  error?: string;
}
