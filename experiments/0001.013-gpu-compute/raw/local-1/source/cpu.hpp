#pragma once
#include <cstdint>
#include <vector>

// @ref LLP 0001.013#3-experiments-and-adoption-order — independent scalar control and optimized CPU competitor
void reference(const uint32_t* input, uint32_t* output, uint32_t width, uint32_t height);
void fused_rows(const uint32_t* input, uint32_t* output, uint32_t width,
                uint32_t begin_row, uint32_t end_row);
float ordered_sum(const std::vector<float>& values);
float tree_sum(std::vector<float> values);
