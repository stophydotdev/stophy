export type StophyErrorCode =
  | "invalid_input"
  | "unauthorized"
  | "insufficient_balance"
  | "forbidden"
  | "sso_required"
  | "not_found"
  | "method_not_allowed"
  | "conflict"
  | "payload_too_large"
  | "blocked"
  | "unsupported_content"
  | "page_too_large"
  | "site_not_found"
  | "rate_limited"
  | "internal"
  | "upstream_unavailable"
  | "timeout"
  | "charge_unresolved"
  | "connection_failed"
  | "no_reply"
  | "wait_timeout"
  | "invalid_signature";

export interface StophyErrorFields {
  code: StophyErrorCode;
  status: number;
  request_id?: string;
  param?: string;
  retry_after?: number;
  job_id?: string;
  cause?: Error;
}

export class StophyError extends Error {
  readonly code: StophyErrorCode;
  readonly status: number;
  readonly request_id?: string;
  readonly param?: string;
  readonly retry_after?: number;
  readonly job_id?: string;

  constructor(message: string, fields: StophyErrorFields) {
    super(message, { cause: fields.cause });
    this.name = "StophyError";
    this.code = fields.code;
    this.status = fields.status;
    this.request_id = fields.request_id;
    this.param = fields.param;
    this.retry_after = fields.retry_after;
    this.job_id = fields.job_id;
  }
}
