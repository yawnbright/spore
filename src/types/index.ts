export type ViewMode = "chat" | "agentDetail" | "personalPage" | "workspace";

export type Role = "user" | "assistant" | "system";

export type ChatStatus = "submitted" | "streaming" | "ready" | "error";

export interface PendingAttachment {
  id: string;
  file: File;
  previewUrl: string | null;
  mediaType: string;
  filename: string;
}

export interface User {
  id: string;
  name: string;
  avatar: string | null;
}

export interface Agent {
  id: string;
  name: string;
  nickname: string | null;
  description: string | null;
  avatar: string | null;
  manifest_path: string;
  agent_dir: string;
  model_provider: string | null;
  model_name: string | null;
  created_at: string;
  updated_at: string;
}

export interface Session {
  id: string;
  title: string;
  agent_id: string | null;
  model_provider: string | null;
  model_name: string | null;
  last_message_preview: string | null;
  created_at: string;
  updated_at: string;
}

export interface Attachment {
  id: string;
  message_id: string;
  name: string;
  file_path: string;
  mime_type: string;
  size: number;
  created_at: string;
}

export interface Message {
  id: string;
  session_id: string;
  role: "user" | "assistant" | "system";
  content: string;
  attachments: readonly Attachment[];
  created_at: string;
}

export interface ModelProvider {
  id: string;
  provider_name: string;
  base_url: string;
  api_type: string;
  api_key: string | null;
  is_preset: boolean;
  created_at: string;
}

export interface PresetModel {
  id: string;
  provider_id: string;
  model_name: string;
  capabilities: Record<string, boolean> | null;
}

export interface ChatStreamPayload {
  session_id: string;
  delta: string;
}

export interface FileEntry {
  name: string;
  relative_path: string;
  is_directory: boolean;
  children: FileEntry[] | null;
}

export interface ChatStreamEndPayload {
  session_id: string;
  message_id: string;
  content: string;
}

export interface ToolStartPayload {
  session_id: string;
  tool_name: string;
  arguments: string;
}

export interface ToolResultPayload {
  session_id: string;
  tool_name: string;
  result: string;
  is_error: boolean;
}

export interface ToolActivity {
  toolName: string;
  arguments: string;
  result?: string;
  isError?: boolean;
  status: "running" | "done";
}
