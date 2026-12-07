function countmem(y)
    d = Dict{Int, Int}()
    for val in y
        if isnan(val)
            continue
        end
        if val in keys(d)
            d[val] += 1
        else
            d[val] = 1
        end
    end
    return d
end


function bfs(size, edges, start)
    distances = Dict{Int, Int}()
    visited = falses(size)
    visited[start] = true
    q = [start]
    distances[start] = 0
    res = []
    while length(q) > 0
        curr = popfirst!(q)
        push!(res, curr)

        for i in 1:size
            if edges[curr, i] > 0 && !visited[i]
                distances[i] = distances[curr] + 1
                visited[i] = true
                push!(q, i)
            end
        end
    end
    return (distances, res)
end


part = ARGS[1]

input = readlines()
connections = [
    [
        parse(Int, j[1]), [
            parse(Int, k) for k in split(j[2], ",")
        ],
    ] for j in [
            split(i, "-") for i in input
        ]
]
nodes = sort(unique(vcat(vcat(connections...)...)))
node_count = length(nodes)
graph = zeros(Int, node_count, node_count)
for i in connections
    lhs = indexin(i[1], nodes)[1]
    for j in i[2]
        rhs = indexin(j, nodes)[1]
        graph[lhs, rhs] = 1
        graph[rhs, lhs] = 1
    end
end


if part == "one"
    corners = []
    for i in 1:node_count
        if sum(graph[i, :]) < 4
            push!(corners, i)
        end
    end

    # println(corners)
    corner_distances = [bfs(node_count, graph, i)[1] for i in corners]
    # println(corner_distances)
    distances = Dict{Int, Int}()
    for i in corner_distances
        for j in i
            # println(j)
            if j[1] in keys(distances)
                distances[j[1]] += j[2]
            else
                distances[j[1]] = j[2]
            end
        end
    end

    # println(distances)
    min_node = [0, node_count * 4]
    for i in distances
        # println(min)
        if i[2] < min_node[2]
            min_node[1] = i[1]
            min_node[2] = i[2]
        end
    end
    println(nodes[min_node[1]])
elseif part == "two"
    corners = []
    for i in 1:node_count
        if sum(graph[i, :]) < 3
            push!(corners, i)
        end
    end
    corner_distances = [bfs(node_count, graph, i)[1] for i in corners]

    # println(node_count)
    # println(corners)

    if length(input) == 7
        println(0)
    end

    target_index = indexin(2026, nodes)[1]
    first_index = indexin(1, nodes)[1]
    ref_indexes = [
        ((29, 59), indexin(2, nodes)[1]),
        ((56, 35), indexin(3, nodes)[1]),
    ]
    w = 40

    for top_left in corner_distances
        for top_right in corner_distances
            coords_y_first = (top_left[first_index] + top_right[first_index] - w) / 2
            coords_x_first = top_left[first_index] - coords_y_first
            offset = (
                47 - coords_x_first,
                30 - coords_y_first,
            )
            # println("$(offset): ($(coords_x_first), $(coords_y_first))")

            for (num, ref) in ref_indexes
                coords_y_ref = (top_left[ref] + top_right[ref] - w) / 2
                coords_x_ref = top_left[ref] - coords_y_ref + offset[1]
                coords_y_ref += offset[2]

                # println("$(num): ($(coords_x_ref), $(coords_y_ref))")
                if num[1] == coords_x_ref && num[2] == coords_y_ref
                    coords_y = (top_left[target_index] + top_right[target_index] - w) / 2
                    coords_x = top_left[target_index] - coords_y + offset[1]
                    coords_y += offset[2]
                    println("SOLUTION: ($(coords_x), $(coords_y))")
                    break
                end
            end
        end
    end
end
# centers = (
#     corner_two[div(node_count, 2)],
#     corner_two[div(node_count, 2) + 1],
#     corner_one[div(node_count, 2)],
#     corner_two[div(node_count, 2) + 1],
# )

# println(corner_one)
# println(corner_two)

# println(centers)
# center_counts = countmem(centers)
# println(center_counts)
# for i in center_counts
#     if i[2] > 1
#         print(i[1])
#     end
# end


# println(graph)
# println(corner)
# println(connections)
# println(nodes)
