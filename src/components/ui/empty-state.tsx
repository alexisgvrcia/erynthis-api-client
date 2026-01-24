import type React from "react";

interface EmptyStateProps {
  icon: React.ComponentType<React.SVGProps<SVGSVGElement>>;
  title: string;
  subtitle?: string;
}

const EmptyState = ({ icon: Icon, title, subtitle }: EmptyStateProps) => (
  <div className="flex items-center justify-center h-full text-muted">
    <div className="text-center">
      <Icon className="w-6 h-6 mx-auto mb-2 text-muted opacity-60" />
      <p className="text-xs font-medium mb-0.5">{title}</p>
      {subtitle && <p className="text-xs text-muted-foreground">{subtitle}</p>}
    </div>
  </div>
);

export default EmptyState;
