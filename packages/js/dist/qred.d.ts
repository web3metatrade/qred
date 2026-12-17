/**
 * SPDX-License-Identifier: LGPL-3.0-or-later
 * QRED-002 Open Standard TypeScript Definitions (@qred/core v2.3.0)
 * Author & Creator: Alex Patrut (https://patrut.com · alex@patrut.com)
 */

export const ALPHABET_B43: string;
export const ALPHABET_B42: string;

export const DOC_TYPES: {
  readonly MARKDOWN: 0;
  readonly INVOICE: 1;
  readonly TABLE: 2;
  readonly SVG: 3;
  readonly STRUCTURED: 4;
  readonly RAW: 5;
  readonly TEMPLATE: 6;
  readonly TEMPLATE_DEF: 7;
};
export const DOC_TYPE_NAMES: readonly string[];

export const CODECS: {
  readonly RAW: 0;
  readonly SP_BPE_AC: 1;
  readonly PPM_W: 2;
  readonly DICT_LZ_AC: 3;
  readonly LZ_PPM_RC: 4;
  readonly DEFLATE_RAW: 5;
  readonly BROTLI_11: 6;
};
export const CODEC_NAMES: readonly string[];
export const THEMES: readonly string[];

export const QTID_TIERS: {
  readonly OFFICIAL: 0;
  readonly COMMUNITY: 1;
  readonly PRIVATE: 2;
  readonly INLINE: 3;
};

export const QRED_STANDARD: Readonly<{
  protocol: 'QRED-002';
  version: string;
  author: 'Alex Patrut';
  authorUrl: 'https://patrut.com';
  docsUrl: 'https://docs.qred.dev';
  license: 'LGPL-3.0-or-later';
  specLicense: 'CC-BY-SA-4.0';
  licenseUrl: 'https://docs.qred.dev/LICENSE.MD';
}>;

export interface QredChainOptions {
  chainId: string;
  seq?: number;
  prevHashHex?: string | null;
  fullHash?: boolean;
  compact?: boolean;
}

export interface EncodeQredOptions {
  docType: number;
  content: unknown;
  baseUrl?: string;
  urlMode?: 'numeric' | 'fragment' | 'path';
  theme?: number | string;
  ecc?: 'L' | 'M' | 'Q' | 'H';
  crc16?: boolean;
  signingKey?: CryptoKey | null;
  publicKeyRaw?: Uint8Array | null;
  keyId?: number | string | null;
  passphrase?: string | null;
  chain?: QredChainOptions | null;
  generateQr?: boolean;
  includeDeflate?: boolean;
}

export interface EncodeQredResult {
  url: string;
  payload: string;
  binary: Uint8Array;
  docHash: string;
  qr?: unknown;
  qrSvg?: string | null;
  metrics: {
    winnerCodec: string;
    winnerCodecId: number;
    rawBytes: number;
    semanticBytes: number;
    compressedBytes: number;
    frameBytes: number;
    urlLength: number;
    qrVersion: number;
    qrSize: number;
    qrUtilizationPct: number;
    encodeMs: number;
  };
}

export interface DecodeQredOptions {
  passphrase?: string | null;
  urlMode?: 'auto' | 'numeric' | 'fragment' | 'path';
  resolveTemplate?: ((qtidInfo: unknown) => unknown | Promise<unknown>) | null;
  resolvePublicKey?: ((keyIdHex: string, kidNum: number) => unknown | Promise<unknown>) | null;
  allowMissingTemplate?: boolean;
}

export interface DecodeQredResult {
  version: number;
  docType: number;
  docTypeName: string;
  codec: number;
  codecName: string;
  theme: number;
  themeName: string;
  content: unknown;
  docHash: string;
  chain: null | {
    chainId: string;
    seq: number;
    prevHashHex: string | null;
    docHash: string;
    isGenesis: boolean;
  };
  integrity: {
    crcValid: boolean | null;
    signed: boolean;
    signatureValid: boolean | null;
    encrypted: boolean;
    publicKeyHex: string | null;
    issuerName: string | null;
    keyIdHex: string | null;
    keyRevoked: boolean;
  };
  decodeMs: number;
}

export function encodeQredLink(options: EncodeQredOptions): Promise<EncodeQredResult>;
export function decodeQredLink(urlOrPayload: string, options?: DecodeQredOptions): Promise<DecodeQredResult>;
export const encodeQuarkLink: typeof encodeQredLink;
export const decodeQuarkLink: typeof decodeQredLink;

export function isBase10Payload(str: string): boolean;
export function encodeBase10(bytes: Uint8Array): string;
export function decodeBase10(str: string): Uint8Array;
export function encodeBase43(bytes: Uint8Array): string;
export function decodeBase43(str: string): Uint8Array;
export function encodeBase42(bytes: Uint8Array): string;
export function decodeBase42(str: string): Uint8Array;
export function encodeBase64Url(bytes: Uint8Array): string;
export function decodeBase64Url(str: string): Uint8Array;

export function crc16ccitt(bytes: Uint8Array): number;
export function sha256Bytes(bytes: Uint8Array): Promise<Uint8Array>;
export function sha256Hex(bytes: Uint8Array): Promise<string>;
export function bytesToHex(bytes: Uint8Array): string;
export function hexToBytes(hex: string): Uint8Array;

export function generateSigningKeyPair(): Promise<{ privateKey: CryptoKey; publicKey: CryptoKey; publicKeyRaw: Uint8Array }>;
export function signPayload(bytes: Uint8Array, privateKey: CryptoKey): Promise<Uint8Array>;
export function verifyPayload(bytes: Uint8Array, signature: Uint8Array, publicKeyRaw: Uint8Array): Promise<boolean>;
export function encryptPayload(bytes: Uint8Array, passphrase: string, additionalData?: Uint8Array | null): Promise<Uint8Array>;
export function decryptPayload(blob: Uint8Array, passphrase: string, additionalData?: Uint8Array | null): Promise<Uint8Array>;

export function verifyDecodedChain(decodedDocs: DecodeQredResult[]): { valid: boolean; errors: string[]; length: number };
export function computeMerkleRoot(docHashesHex: string[]): Promise<string | null>;
export function generateMerkleProof(docHashesHex: string[], index: number): Promise<unknown[]>;
export function verifyMerkleProof(docHashHex: string, proof: unknown[], expectedRootHex: string): Promise<boolean>;

export function encodeQR(text: string, ecc?: 'L' | 'M' | 'Q' | 'H', minVersion?: number): unknown;
export function qrToSvg(qr: unknown, opts?: { quietZone?: number; fg?: string; bg?: string; rounded?: boolean }): string;
export function qrToPng(qr: unknown, opts?: { scale?: number; quietZone?: number; fg?: string; bg?: string }): Promise<Uint8Array>;
