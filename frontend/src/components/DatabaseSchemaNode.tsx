import React from 'react';
import { Handle, Position } from '@xyflow/react';
import { Key, Link as LinkIcon, Table } from 'lucide-react';
import type { VdvTableSchema } from '../metadata/vdv_schema';

interface DatabaseSchemaNodeProps {
  data: {
    schema: VdvTableSchema;
    rowCount: number;
  };
}

export const DatabaseSchemaNode: React.FC<DatabaseSchemaNodeProps> = ({ data }) => {
  const { schema, rowCount } = data;

  return (
    <div className="bg-slate-800 border-2 border-slate-700 rounded-xl shadow-2xl min-w-[200px] overflow-hidden text-slate-100">
      {/* Header */}
      <div className="bg-slate-900 px-4 py-2 border-b border-slate-700 flex items-center justify-between gap-3">
        <div className="flex items-center gap-2">
          <Table size={16} className="text-blue-400" />
          <div className="flex flex-col">
            <span className="text-xs font-bold text-slate-400 leading-none">{schema.name_de}</span>
            <span className="text-sm font-bold text-white">{schema.name}</span>
          </div>
        </div>
        <span className="text-[10px] bg-slate-700 px-1.5 py-0.5 rounded text-slate-300">
          {rowCount.toLocaleString()} rows
        </span>
      </div>

      {/* Columns */}
      <div className="px-1 py-1">
        {schema.columns.map((col) => (
          <div 
            key={col.name} 
            className="relative px-3 py-1.5 flex items-center justify-between group hover:bg-slate-700/50 rounded-md transition-colors"
          >
            {/* Input handle (for Incoming FKs) */}
            {col.isPk && (
              <Handle 
                type="target" 
                position={Position.Left} 
                id={`${schema.name}-${col.name}-target`}
                className="!bg-emerald-500 !w-2 !h-2 !-left-1"
              />
            )}

            <div className="flex items-center gap-2 overflow-hidden">
              {col.isPk ? (
                <Key size={12} className="text-emerald-400 shrink-0" />
              ) : col.fk ? (
                <LinkIcon size={12} className="text-blue-400 shrink-0" />
              ) : (
                <div className="w-3" />
              )}
              <span className="text-xs font-medium truncate text-slate-300 group-hover:text-white">
                {col.name}
              </span>
            </div>

            {/* Output handle (for FK references) */}
            {col.fk && (
              <Handle 
                type="source" 
                position={Position.Right} 
                id={`${schema.name}-${col.name}-source`}
                className="!bg-blue-500 !w-2 !h-2 !-right-1"
              />
            )}
          </div>
        ))}
      </div>
    </div>
  );
};
