#!/usr/bin/env ruby

# to run, include your input as the second arg. e.g.:
# ruby Day09.rb input.txt

input_points = []
ARGF.each_line do |line|
  line = line.strip
  next if line.empty?
  x_str, y_str = line.split(',')
  input_points << [x_str.to_i, y_str.to_i]
end

if input_points.length < 2
  puts "0\n0"
  exit
end

def compute_part1_max_area(red_points)
  count = red_points.length
  max_area = 0
  (0...count).each do |i|
    x1, y1 = red_points[i]
    (i + 1...count).each do |j|
      x2, y2 = red_points[j]
      width = (x1 - x2).abs + 1
      height = (y1 - y2).abs + 1
      area = width * height
      max_area = area if area > max_area
    end
  end
  max_area
end

max_area_part1 = compute_part1_max_area(input_points)

polygon_points = input_points.dup
polygon_points << polygon_points[0] if polygon_points[0] != polygon_points[-1]

x_coords = polygon_points.map { |x, _y| x }.uniq.sort
y_coords = polygon_points.map { |_x, y| y }.uniq.sort

compressed_x_index = {}
x_coords.each_with_index { |xv, idx| compressed_x_index[xv] = idx }

compressed_y_index = {}
y_coords.each_with_index { |yv, idx| compressed_y_index[yv] = idx }

compressed_width = x_coords.length - 1
compressed_height = y_coords.length - 1

def polygon_contains_point(px, py, polygon_vertices)
  inside = false
  final_index = polygon_vertices.length - 1
  (0...final_index).each do |i|
    x1, y1 = polygon_vertices[i]
    x2, y2 = polygon_vertices[i + 1]
    if x1 == x2
      if px == x1 && [y1, y2].min <= py && py <= [y1, y2].max
        return true
      end
    end
    if y1 == y2
      if py == y1 && [x1, x2].min <= px && px <= [x1, x2].max
        return true
      end
    end
    if (y1 > py) != (y2 > py)
      intersect_x = x1 + (py - y1) * (x2 - x1).to_f / (y2 - y1)
      inside = !inside if intersect_x > px
    end
  end
  inside
end

inside_cell_grid = Array.new(compressed_height) { Array.new(compressed_width, 0) }

(0...compressed_height).each do |row|
  mid_y = (y_coords[row] + y_coords[row + 1]) * 0.5
  (0...compressed_width).each do |col|
    mid_x = (x_coords[col] + x_coords[col + 1]) * 0.5
    inside_cell_grid[row][col] = polygon_contains_point(mid_x, mid_y, polygon_points) ? 1 : 0
  end
end

prefix_sum = Array.new(compressed_height + 1) { Array.new(compressed_width + 1, 0) }

(0...compressed_height).each do |row|
  running_row_sum = 0
  (0...compressed_width).each do |col|
    running_row_sum += inside_cell_grid[row][col]
    prefix_sum[row + 1][col + 1] = prefix_sum[row][col + 1] + running_row_sum
  end
end

rect_query = lambda do |x1, y1, x2, y2|
  prefix_sum[y2][x2] - prefix_sum[y1][x2] - prefix_sum[y2][x1] + prefix_sum[y1][x1]
end

mapped_vertices = []
polygon_points[0...-1].each do |xv, yv|
  mapped_vertices << [xv, yv, compressed_x_index[xv], compressed_y_index[yv]]
end

vertex_count = mapped_vertices.length
max_area_part2 = 0

(0...vertex_count).each do |i|
  x1, y1, ix1, iy1 = mapped_vertices[i]
  (i + 1...vertex_count).each do |j|
    x2, y2, ix2, iy2 = mapped_vertices[j]
    next if x1 == x2 || y1 == y2
    low_x, high_x = x1 < x2 ? [x1, x2] : [x2, x1]
    low_y, high_y = y1 < y2 ? [y1, y2] : [y2, y1]
    cx_low = compressed_x_index[low_x]
    cx_high = compressed_x_index[high_x]
    cy_low = compressed_y_index[low_y]
    cy_high = compressed_y_index[high_y]
    next if cx_low == cx_high || cy_low == cy_high
    interior_width = cx_high - cx_low
    interior_height = cy_high - cy_low
    interior_total = interior_width * interior_height
    interior_sum = rect_query.call(cx_low, cy_low, cx_high, cy_high)
    next if interior_sum != interior_total
    tile_width = (x1 - x2).abs + 1
    tile_height = (y1 - y2).abs + 1
    tile_area = tile_width * tile_height
    max_area_part2 = tile_area if tile_area > max_area_part2
  end
end

puts max_area_part1
puts max_area_part2
