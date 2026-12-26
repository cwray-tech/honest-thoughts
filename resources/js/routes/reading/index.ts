import { queryParams, type RouteQueryOptions, type RouteDefinition } from './../../wayfinder'

/**
 * @see src/http/handlers/reading_places.rs
 * @route '/reading'
 */
export const index = (options?: RouteQueryOptions): RouteDefinition<'get'> => ({
    url: index.url(options),
    method: 'get',
})

index.url = (options?: RouteQueryOptions) => '/reading' + queryParams(options)

const reading = {
    index: Object.assign(index, index),
}

export default reading
