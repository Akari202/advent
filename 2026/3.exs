defmodule Aoc do
  def process_cell_one(input, value, tl_row_idx, tl_col_idx, acc) do
    if value == "#" do
      Enum.drop(Enum.at(input, tl_row_idx), tl_col_idx + 1)
      |> Enum.with_index(1)
      |> Enum.reduce(acc, fn {value, index}, count ->
        if value == "#" do
          bottom_row = Enum.at(input, tl_row_idx + index)

          if bottom_row && Enum.at(bottom_row, tl_col_idx) == "#" &&
               Enum.at(bottom_row, tl_col_idx + index) == "#" do
            # IO.puts("Square tl: (#{tl_row_idx}, #{tl_col_idx}), size: #{index}")
            count + 1
          else
            count
          end
        else
          count
        end
      end)
    else
      acc
    end
  end

  # Negative indexing is great until it wastes hours
  def at(_enum, index) when index < 0, do: nil
  def at(enum, index), do: Enum.at(enum, index)

  def process_cell_two(input, value, tl_row_idx, tl_col_idx, acc) do
    if value == "#" do
      input
      |> Enum.with_index()
      |> Enum.reduce(acc, fn {row, r}, acc ->
        row
        |> Enum.with_index()
        |> Enum.reduce(acc, fn {i, c}, inner_acc ->
          if i == "#" and r >= tl_row_idx and
               c > tl_col_idx and
               {r, c} != {tl_row_idx, tl_col_idx} do
            br = [r + c - tl_col_idx, c + tl_row_idx - r]
            bl = [tl_row_idx + c - tl_col_idx, tl_col_idx - r + tl_row_idx]

            bottom_row = Enum.at(input, Enum.at(br, 0))
            left_row = Enum.at(input, Enum.at(bl, 0))

            # IO.puts(
            #   "tl: (#{tl_row_idx}, #{tl_col_idx}) tr: (#{r}, #{c}), br: (#{Enum.at(br, 0)}, #{Enum.at(br, 1)}), bl: (#{Enum.at(bl, 0)}, #{Enum.at(bl, 1)})"
            # )

            if bottom_row && left_row && Aoc.at(bottom_row, Enum.at(br, 1)) == "#" &&
                 Aoc.at(left_row, Enum.at(bl, 1)) == "#" do
              # IO.puts("Found a square!")
              inner_acc + 1
            else
              inner_acc
            end
          else
            inner_acc
          end
        end)
      end)
    else
      acc
    end
  end
end

input =
  IO.read(:stdio, :eof)
  |> String.split("\n")
  |> Enum.map(&(String.trim(&1) |> String.codepoints()))

part = System.argv() |> Enum.at(0)

result =
  input
  |> Enum.with_index()
  |> Enum.reduce(0, fn {row, tl_row_idx}, acc ->
    row
    |> Enum.with_index()
    |> Enum.reduce(acc, fn {value, tl_col_idx}, inner_acc ->
      if part == "one" do
        Aoc.process_cell_one(input, value, tl_row_idx, tl_col_idx, inner_acc)
      else
        Aoc.process_cell_two(input, value, tl_row_idx, tl_col_idx, inner_acc)
      end
    end)
  end)

IO.puts(result)
