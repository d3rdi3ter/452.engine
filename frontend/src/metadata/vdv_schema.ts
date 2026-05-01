export interface VdvTableSchema {
  name: string;
  name_de: string;
  columns: VdvColumnSchema[];
}

export interface VdvColumnSchema {
  name: string;
  isPk?: boolean;
  fk?: { table: string; column: string };
}

export const VDV_SCHEMA: Record<string, VdvTableSchema> = {
  STOP: {
    name: "STOP",
    name_de: "REC_ORT",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "ORT_NR", isPk: true },
      { name: "ORT_NAME" },
      { name: "ORT_REF_ORT", fk: { table: "STOP", column: "ORT_NR" } },
    ]
  },
  STOP_POINT: {
    name: "STOP_POINT",
    name_de: "REC_HP",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "ORT_NR", isPk: true, fk: { table: "STOP", column: "ORT_NR" } },
      { name: "HALTEPUNKT_NR", isPk: true },
    ]
  },
  LINE: {
    name: "LINE",
    name_de: "REC_LID",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "LI_NR", isPk: true },
      { name: "STR_LI_VAR", isPk: true },
      { name: "LIDNAME" },
    ]
  },
  ROUTE_SEQUENCE: {
    name: "ROUTE_SEQUENCE",
    name_de: "LID_VERLAUF",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "LI_NR", isPk: true, fk: { table: "LINE", column: "LI_NR" } },
      { name: "STR_LI_VAR", isPk: true, fk: { table: "LINE", column: "STR_LI_VAR" } },
      { name: "LI_LFD_NR", isPk: true },
      { name: "ORT_NR", fk: { table: "STOP", column: "ORT_NR" } },
    ]
  },
  JOURNEY: {
    name: "JOURNEY",
    name_de: "REC_FRT",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "FRT_FID", isPk: true },
      { name: "LI_NR", fk: { table: "LINE", column: "LI_NR" } },
      { name: "TAGESART_NR", fk: { table: "DAY_TYPE", column: "TAGESART_NR" } },
      { name: "UM_UID", fk: { table: "BLOCK", column: "UM_UID" } },
    ]
  },
  BLOCK: {
    name: "BLOCK",
    name_de: "REC_UMLAUF",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "UM_UID", isPk: true },
      { name: "TAGESART_NR", fk: { table: "DAY_TYPE", column: "TAGESART_NR" } },
    ]
  },
  DAY_TYPE: {
    name: "DAY_TYPE",
    name_de: "MENGE_TAGESART",
    columns: [
      { name: "BASIS_VERSION", isPk: true },
      { name: "TAGESART_NR", isPk: true },
      { name: "TAGESART_TEXT" },
    ]
  }
};
