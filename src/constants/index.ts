import {
  Code,
  Database,
  File,
  DocumentCode2 as FileCode,
  FileText,
  Globe,
  Grid,
  Hashtag as Hash,
  Key,
  Link,
  Link as LinkIcon,
  Lock,
  Settings,
  Shield,
  Upload,
  User,
} from "reicon-react";
import type { DropdownOption } from "@/types/data";

export const httpMethods = [
  {
    value: "GET",
    label: "GET",
  },
  {
    value: "POST",
    label: "POST",
  },
  {
    value: "PUT",
    label: "PUT",
  },
  {
    value: "DELETE",
    label: "DELETE",
  },
  {
    value: "PATCH",
    label: "PATCH",
  },
  {
    value: "HEAD",
    label: "HEAD",
  },
  {
    value: "OPTIONS",
    label: "OPTIONS",
  },
  {
    value: "CUSTOM",
    label: "CUSTOM",
  },
] as DropdownOption[];

export const AUTH_TYPES = [
  { value: "none", label: "No Auth", icon: Shield },
  { value: "inherit", label: "Inherit", icon: LinkIcon },
  { value: "basic", label: "Basic Auth", icon: User },
  { value: "bearer", label: "Bearer Token", icon: Key },
  { value: "apikey", label: "API Key", icon: Lock },
  { value: "oauth2", label: "OAuth 2.0", icon: Globe },
  { value: "custom", label: "Custom", icon: Settings },
] as DropdownOption[];

export const BODY_TYPES = [
  { value: "none", label: "No Body", icon: FileText },
  { value: "text", label: "Text", icon: File },
  { value: "form", label: "Form Data", icon: FileCode },
  { value: "binary", label: "Binary", icon: Upload },
  { value: "graphql", label: "GraphQL", icon: Hash },
] as DropdownOption[];

export const TEXT_SUBTYPES = [
  { value: "raw", label: "Raw", icon: File },
  { value: "json", label: "JSON", icon: Code },
  { value: "xml", label: "XML", icon: Database },
  { value: "yaml", label: "YAML", icon: Settings },
] as DropdownOption[];

export const FORM_SUBTYPES = [
  { value: "urlencoded", label: "URL Encoded", icon: Link },
  { value: "multipart", label: "Multipart", icon: Grid },
] as DropdownOption[];

export const TABS = [
  { id: "body", label: "Body" },
  { id: "params", label: "Params" },
  { id: "headers", label: "Headers" },
  { id: "auth", label: "Auth" },
] as const;

export const RESPONSE_TABS = (headerCount: number) => [
  { id: "body", label: "Body" },
  { id: "headers", label: `Headers (${headerCount})` },
];

export const VIEW_MODE_OPTIONS = [
  { value: "pretty", label: "Pretty" },
  { value: "raw", label: "Raw" },
];

export const TOKEN_TYPE_OPTIONS = [
  { value: "Bearer", label: "Bearer" },
  { value: "Token", label: "Token" },
  { value: "JWT", label: "JWT" },
];

export const LOCATION_OPTIONS = [
  { value: "header", label: "Header" },
  { value: "query", label: "Query Parameter" },
];
