export type FormatOption = {
  value: string;
  label: string;
};

export type FileInfo = {
  fileName: string;
  filePath: string;
  extension: string;
  category: string;
  sizeBytes: number;
  formats: FormatOption[];
  converterAvailable: boolean;
  capabilityMessage: string | null;
};

export type ConversionResult = {
  outputPath: string;
  bytesWritten: number;
  outputFormat: string;
};

export type UpdateNotice = {
  version: string;
  body: string;
};
