import React, { useCallback, useMemo } from 'react';
import {
  ReactFlow,
  useNodesState,
  useEdgesState,
  addEdge,
  Background,
  Controls,
  ConnectionMode,
  MarkerType
} from '@xyflow/react';
import type { Connection } from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import dagre from 'dagre';
import { DatabaseSchemaNode } from './DatabaseSchemaNode';
import { VDV_SCHEMA } from '../metadata/vdv_schema';
import type { VdvDataset } from '../types/vdv';
import { Layout, Maximize2 } from 'lucide-react';

const nodeTypes = {
  databaseTable: DatabaseSchemaNode,
};

interface SchemaExplorerProps {
  dataset: VdvDataset;
}

const dagreGraph = new dagre.graphlib.Graph();
dagreGraph.setDefaultEdgeLabel(() => ({}));

const nodeWidth = 250;
const nodeHeight = 200;

const getLayoutedElements = (nodes: any[], edges: any[], direction = 'LR') => {
  const isHorizontal = direction === 'LR';
  dagreGraph.setGraph({ rankdir: direction });

  nodes.forEach((node) => {
    dagreGraph.setNode(node.id, { width: nodeWidth, height: nodeHeight });
  });

  edges.forEach((edge) => {
    dagreGraph.setEdge(edge.source, edge.target);
  });

  dagre.layout(dagreGraph);

  return {
    nodes: nodes.map((node) => {
      const nodeWithPosition = dagreGraph.node(node.id);
      return {
        ...node,
        targetPosition: isHorizontal ? 'left' : 'top',
        sourcePosition: isHorizontal ? 'right' : 'bottom',
        position: {
          x: nodeWithPosition.x - nodeWidth / 2,
          y: nodeWithPosition.y - nodeHeight / 2,
        },
      };
    }),
    edges,
  };
};

export const SchemaExplorer: React.FC<SchemaExplorerProps> = ({ dataset }) => {
  // Generate Initial Nodes and Edges from Metadata
  const { nodes: initialNodes, edges: initialEdges } = useMemo(() => {
    const nodes: any[] = [];
    const edges: any[] = [];

    Object.values(VDV_SCHEMA).forEach((table) => {
      // Find row count from dataset if available
      const rowCount = (dataset as any)[table.name.toLowerCase() + 's']?.length || 0;

      nodes.push({
        id: table.name,
        type: 'databaseTable',
        data: { schema: table, rowCount },
        position: { x: 0, y: 0 },
      });

      table.columns.forEach((col) => {
        if (col.fk) {
          edges.push({
            id: `e-${table.name}-${col.name}-${col.fk.table}`,
            source: table.name,
            target: col.fk.table,
            sourceHandle: `${table.name}-${col.name}-source`,
            targetHandle: `${col.fk.table}-${col.fk.column}-target`,
            animated: true,
            style: { stroke: '#3b82f6', strokeWidth: 2 },
            markerEnd: {
              type: MarkerType.ArrowClosed,
              color: '#3b82f6',
            },
          });
        }
      });
    });

    return getLayoutedElements(nodes, edges);
  }, [dataset]);

  const [nodes, setNodes, onNodesChange] = useNodesState(initialNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState(initialEdges);

  const onConnect = useCallback(
    (params: Connection) => setEdges((eds) => addEdge(params, eds)),
    [setEdges]
  );

  const onLayout = useCallback(() => {
    const { nodes: layoutedNodes, edges: layoutedEdges } = getLayoutedElements(
      nodes,
      edges
    );

    setNodes([...layoutedNodes]);
    setEdges([...layoutedEdges]);
  }, [nodes, edges, setNodes, setEdges]);

  return (
    <div className="h-screen w-full bg-slate-950 relative">
      <div className="absolute top-4 right-4 z-10 flex gap-2">
        <button 
          onClick={onLayout}
          className="bg-slate-800 hover:bg-slate-700 text-white px-4 py-2 rounded-lg border border-slate-700 flex items-center gap-2 shadow-xl transition-all"
        >
          <Layout size={18} /> Auto-Layout
        </button>
      </div>

      <header className="absolute top-4 left-4 z-10">
        <h1 className="text-2xl font-bold text-white bg-slate-900/50 backdrop-blur px-4 py-2 rounded-lg border border-slate-800 flex items-center gap-2">
          <Maximize2 className="text-blue-400" /> VDV452 Schema Explorer
        </h1>
      </header>

      <ReactFlow
        nodes={nodes}
        edges={edges}
        onNodesChange={onNodesChange}
        onEdgesChange={onEdgesChange}
        onConnect={onConnect}
        nodeTypes={nodeTypes}
        connectionMode={ConnectionMode.Loose}
        fitView
      >
        <Background color="#1e293b" gap={20} />
        <Controls className="!bg-slate-800 !border-slate-700 !fill-white" />
      </ReactFlow>
    </div>
  );
};
