!/usr/bin/env ruby
require "set"

# Usage: cat input11.txt| ruby day11.rb svr "dac,fft"

EXAMPLE_INPUT = <<~DATA
  svr: aaa bbb
  aaa: fft
  fft: ccc
  bbb: tty
  tty: ccc
  ccc: ddd eee
  ddd: hub
  hub: fff
  eee: dac
  dac: fff
  fff: ggg hhh
  ggg: out
  hhh: out
DATA

def build_graph(input_text)
  graph = {}

  input_text.strip.split("\n").each do |line|
    next if line.strip.empty?

    device, outputs = line.split(":", 2)
    device_name = device.strip
    output_list = outputs.to_s.strip.split(/\s+/).reject(&:empty?)
    graph[device_name] = output_list
  end

  graph
end

def parse_required_nodes(required_string)
  required_string.split(",").map(&:strip).reject(&:empty?)
end

def count_paths_with_required(input_text, start_node, required_nodes_string)
  graph = build_graph(input_text)
  required_nodes = parse_required_nodes(required_nodes_string)

  memo = {}
  all_required_mask = (1 << required_nodes.length) - 1

  find_path_count = lambda do |node_name, required_mask|
    if node_name == "out"
      return required_mask == all_required_mask ? 1 : 0
    end

    key = [node_name, required_mask]
    return memo[key] if memo.key?(key)

    outputs = graph[node_name]
    if outputs.nil? || outputs.empty?
      memo[key] = 0
      return 0
    end

    total_paths_for_state = 0

    outputs.each do |next_node_name|
      new_mask = required_mask
      required_index = required_nodes.index(next_node_name)
      if required_index
        new_mask |= (1 << required_index)
      end

      total_paths_for_state += find_path_count.call(next_node_name, new_mask)
    end

    memo[key] = total_paths_for_state
    total_paths_for_state
  end

  initial_mask = 0
  start_index = required_nodes.index(start_node)
  if start_index
    initial_mask |= (1 << start_index)
  end

    path_count = find_path_count.call(start_node, initial_mask)

  {
    count: path_count,
    memo_size: memo.size
  }
end

def format_number_with_commas(number)
  number.to_s.reverse.scan(/\d{1,3}/).join(",").reverse
end

# --- main ---

start_node = ARGV[0] || "svr"
required_nodes_string = ARGV[1] || "dac,fft"

if STDIN.tty?
  input_text = EXAMPLE_INPUT
else
  stdin_text = STDIN.read
  input_text = stdin_text.strip.empty? ? EXAMPLE_INPUT : stdin_text
end

result = count_paths_with_required(input_text, start_node, required_nodes_string)
count = result[:count]
memo_size = result[:memo_size]

puts "Start node: #{start_node}"
puts "Required nodes: #{required_nodes_string}"
puts "Result: #{format_number_with_commas(count)} paths found"
puts "Computed #{format_number_with_commas(memo_size)} DP states"
