import 'package:flutter/material.dart';

import 'package:hermes_app/ui/theme/app_dimensions.dart';

/// Horizontal row of tappable path segments.  Each segment navigates to that
/// directory.
class BreadcrumbNav extends StatelessWidget {
  const BreadcrumbNav({
    super.key,
    required this.path,
    required this.onNavigate,
  });

  /// Relative path from workspace root; empty string or '/' means root.
  final String path;

  /// Called when the user taps a segment.  The string is the relative path to
  /// that directory (empty string for workspace root).
  final ValueChanged<String> onNavigate;

  @override
  Widget build(BuildContext context) {
    final scheme = Theme.of(context).colorScheme;
    final segments = <_Segment>[
      _Segment(label: '工作区', path: ''),
      ...path
          .split('/')
          .where((s) => s.isNotEmpty)
          .map((s) => _Segment(label: s, path: s)),
    ];

    // Build cumulative paths: each segment links to everything up to it.
    final cumulative = <String>[];
    for (final s in segments.skip(1)) {
      cumulative.add(
        cumulative.isEmpty ? s.path : '${cumulative.last}/${s.path}',
      );
    }

    return SingleChildScrollView(
      scrollDirection: Axis.horizontal,
      child: Row(
        children: [
          // Root "工作区"
          _buildSegment(context, segments.first.label, '', 0, scheme),
          // Children
          for (int i = 1; i < segments.length; i++) ...[
            Icon(Icons.chevron_right,
                size: 16, color: scheme.onSurfaceVariant.withValues(alpha: 0.5)),
            _buildSegment(context, segments[i].label, cumulative[i - 1], i, scheme),
          ],
        ],
      ),
    );
  }

  Widget _buildSegment(
      BuildContext context, String label, String targetPath, int depth, ColorScheme scheme) {
    final isLast = depth == _segmentCount(path) - 1;
    return InkWell(
      borderRadius: BorderRadius.circular(HermesRadius.sm),
      onTap: isLast ? null : () => onNavigate(targetPath),
      child: Padding(
        padding: const EdgeInsets.symmetric(
            horizontal: HermesSpacing.xs, vertical: HermesSpacing.sm),
        child: Text(
          label,
          maxLines: 1,
          overflow: TextOverflow.ellipsis,
          style: TextStyle(
            fontSize: 13,
            fontWeight: isLast ? FontWeight.w600 : FontWeight.w400,
            color: isLast ? scheme.onSurface : scheme.primary,
          ),
        ),
      ),
    );
  }

  int _segmentCount(String p) {
    if (p.isEmpty) return 1;
    return p.split('/').where((s) => s.isNotEmpty).length + 1;
  }
}

class _Segment {
  const _Segment({required this.label, required this.path});
  final String label;
  final String path;
}
